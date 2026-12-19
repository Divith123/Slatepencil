//! Setting up an institution: the wizard's answers saved, read back, and the institution thrown
//! away. Also the check that a workspace address is free and the path an owner sets up on.
//!
//! All of it belongs to the signed-in account and to the institution it is working in; only the
//! owner changes or deletes the institution.

mod address;
pub mod input;
mod read;
mod values;
mod write;

use api_contract::ApiError;
use authz::roles::{OWNER_ROLE, is_portal_role};
use axum::{
    Json,
    extract::{DefaultBodyLimit, State},
    http::{HeaderMap, StatusCode},
};
use domain_core::text::is_js_space;
use domain_institution::workspace::is_subdomain;
use serde::Serialize;
use serde_json::Value;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

pub use read::OnboardingSaved;
pub use write::create;

use crate::{
    error::AppError,
    extract::kinds::SignedIn,
    http::{Done, JsonBody, Params, query_object},
    state::AppState,
    storage::{Failure, Objects},
    workspace::{Active, membership_of},
};

/// The body of a saved institution.
#[derive(Debug, Serialize, ToSchema)]
pub struct OnboardingWorkspace {
    /// The institution as the wizard saved it.
    #[schema(value_type = Object)]
    pub workspace: Value,
}

/// Whether an address is still free.
#[derive(Debug, Serialize, ToSchema)]
pub struct SubdomainAvailability {
    /// True when no other institution has it.
    pub available: bool,
}

/// The path that was recorded.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SetupChosen {
    /// `import`, `migration` or `scratch`.
    pub setup_source: String,
}

/// Load the institution the signed-in user is working in.
#[utoipa::path(
    get,
    path = "/v1/onboarding",
    tag = "onboarding",
    responses(
        (status = 200, description = "The saved institution, or null when none exists", body = OnboardingSaved),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
async fn read(
    State(state): State<AppState>,
    active: Active,
) -> Result<Json<OnboardingSaved>, AppError> {
    let Some(membership) = &active.membership else {
        return Ok(Json(OnboardingSaved { workspace: None }));
    };
    let mut conn = state.pool.acquire().await?;
    let workspace = if is_portal_role(&membership.role) {
        read::parent_json(&mut conn, &membership.workspace_id).await?
    } else {
        read::staff_json(&mut conn, &membership.workspace_id).await?
    };
    Ok(Json(OnboardingSaved { workspace }))
}

/// Create or update the institution from the onboarding wizard. Only the owner may.
#[utoipa::path(
    put,
    path = "/v1/onboarding",
    tag = "onboarding",
    request_body(content = Value, description = "identity, location, people, configuration, branding, plan"),
    responses(
        (status = 200, body = OnboardingWorkspace),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "Only the owner can set up the workspace", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "That address is taken", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 413, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
async fn save(
    State(state): State<AppState>,
    active: Active,
    objects: Objects,
    JsonBody(body): JsonBody,
) -> Result<Json<OnboardingWorkspace>, Failure> {
    if let Some(membership) = &active.membership
        && membership.role != OWNER_ROLE
    {
        return Err(
            ApiError::Forbidden("Only the owner can set up the workspace.".to_owned()).into(),
        );
    }
    let existing = active.membership.as_ref().map(|m| m.workspace_id.as_str());
    let workspace = write::write(&state, &objects, &active.user, &body, existing).await?;
    Ok(Json(OnboardingWorkspace { workspace }))
}

/// Whether a workspace address is still free.
#[utoipa::path(
    get,
    path = "/v1/onboarding/subdomain",
    tag = "onboarding",
    params(
        ("value" = Option<String>, Query, description = "The address to check (at most 63 characters)"),
        ("new" = Option<String>, Query, description = "`1` while setting up one more institution"),
    ),
    responses(
        (status = 200, body = SubdomainAvailability),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
async fn availability(
    State(state): State<AppState>,
    user: SignedIn,
    headers: HeaderMap,
    params: Params,
) -> Result<Json<SubdomainAvailability>, AppError> {
    let kept = input::availability_query(&query_object(&params))?;
    let slug = kept
        .text("value")
        .unwrap_or_default()
        .trim_matches(is_js_space)
        .to_lowercase();
    if !is_subdomain(&slug) {
        return Ok(Json(SubdomainAvailability { available: false }));
    }
    // Setting up again may keep the address the person already has; adding one never may, and
    // then the institution a tab shows does not matter.
    let own = if kept.text("new") == Some("1") {
        None
    } else {
        membership_of(&state, &headers, &user.id)
            .await?
            .map(|m| m.workspace_id)
    };
    let clash: bool = sqlx::query_scalar(
        "select exists (select 1 from workspace where subdomain = $1 and ($2::text is null or id <> $2))",
    )
    .bind(&slug)
    .bind(own)
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(SubdomainAvailability { available: !clash }))
}

/// Delete the institution being worked in, and everything in it. It cannot be undone, so the name
/// must be sent exactly to show the person means it.
#[utoipa::path(
    delete,
    path = "/v1/onboarding",
    tag = "onboarding",
    request_body(content = Value, description = "confirm: the institution's name, exactly"),
    responses(
        (status = 200, body = Done),
        (status = 400, description = "The name sent does not match", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "Only the owner can delete an institution", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "There is no institution to delete", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
async fn discard(
    State(state): State<AppState>,
    active: Active,
    JsonBody(body): JsonBody,
) -> Result<Json<Done>, AppError> {
    let kept = input::discard_body(&body)?;
    let missing = || ApiError::not_found("There is no institution to delete.");
    let membership = active.membership.as_ref().ok_or_else(missing)?;
    if membership.role != OWNER_ROLE {
        return Err(
            ApiError::Forbidden("Only the owner can delete the institution.".to_owned()).into(),
        );
    }
    let mut tx = state.pool.begin().await?;
    let name: String = sqlx::query_scalar("select name from workspace where id = $1 for update")
        .bind(&membership.workspace_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(missing)?;
    let confirmed = kept
        .text("confirm")
        .is_some_and(|typed| typed.trim_matches(is_js_space) == name);
    if !confirmed {
        return Err(ApiError::invalid("Type the institution's name exactly to delete it.").into());
    }
    sqlx::query("delete from workspace where id = $1")
        .bind(&membership.workspace_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    tracing::warn!(workspace = %membership.workspace_id, user = %active.user.id, "an institution was deleted");
    Ok(Json(Done::ok()))
}

/// Record which path the owner is setting the institution up on.
#[utoipa::path(
    post,
    path = "/v1/onboarding/setup",
    tag = "onboarding",
    request_body(content = Value, description = "source: import, migration or scratch"),
    responses(
        (status = 201, body = SetupChosen),
        (status = 400, description = "Unknown path", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
async fn choose_setup_path(
    State(state): State<AppState>,
    active: Active,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<SetupChosen>), AppError> {
    let kept = input::setup_body(&body)?;
    let source = kept.text("source").unwrap_or_default();
    let chosen: Option<String> = match &active.membership {
        Some(membership) => sqlx::query_scalar(
            "update workspace set setup_source = $1, updated_at = now() at time zone 'utc'
                  where id = $2 and user_id = $3 returning setup_source",
        )
        .bind(source)
        .bind(&membership.workspace_id)
        .bind(&active.user.id)
        .fetch_optional(&state.pool)
        .await?
        .flatten(),
        None => None,
    };
    let setup_source =
        chosen.ok_or_else(|| ApiError::not_found("Finish setting up your institution first."))?;
    Ok((StatusCode::CREATED, Json(SetupChosen { setup_source })))
}

/// The onboarding routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(read, save, discard))
        .layer(DefaultBodyLimit::max(WORKSPACE_BODY_LIMIT))
        .routes(routes!(choose_setup_path))
        .routes(routes!(availability))
}

/// The most bytes a wizard request may carry: the answers are capped at 600 KB of JSON and a
/// logo travels as text inside them. It is the limit of `PUT /v1/onboarding` and of
/// `POST /v1/workspaces`; every other request keeps the router-wide limit.
pub const WORKSPACE_BODY_LIMIT: usize = 1024 * 1024;
