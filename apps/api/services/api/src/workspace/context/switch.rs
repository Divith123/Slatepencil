//! The institutions one account belongs to, and moving between them.

use authz::roles::role_label;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::Serialize;
use serde_json::Value;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::{
    error::AppError,
    extract::kinds::SignedIn,
    http::{Done, JsonBody, record_id},
    onboarding,
    state::AppState,
    storage::{Failure, Objects},
};
use api_contract::ApiError;

/// One institution an account belongs to, as the switcher lists it.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceChoice {
    /// The institution.
    pub workspace_id: String,
    /// The role the account holds there.
    pub role: String,
    /// What the institution is called.
    pub name: String,
    /// Its type.
    #[serde(rename = "type")]
    pub kind_of_institution: String,
    /// What it is under its type.
    pub institution_kind: String,
    /// Its country.
    pub country_code: String,
    /// Its logo, if it has one.
    pub logo: Option<String>,
    /// The one the account is working in right now.
    pub active: bool,
    /// What the role is called.
    pub role_label: String,
}

/// Every institution the account belongs to.
#[derive(Debug, Serialize, ToSchema)]
pub struct WorkspaceChoices {
    /// In the order they joined.
    pub workspaces: Vec<WorkspaceChoice>,
}

/// An institution just set up.
#[derive(Debug, Serialize, ToSchema)]
pub struct WorkspaceCreated {
    /// The institution as the wizard saved it.
    #[schema(value_type = Object)]
    pub workspace: Value,
}

#[derive(FromRow)]
struct Row {
    id: String,
    workspace_id: String,
    role: String,
    name: String,
    kind_of_institution: String,
    institution_kind: String,
    country_code: String,
    logo: Option<String>,
    last_active_ms: i64,
}

/// Every institution the signed-in user belongs to.
#[utoipa::path(
    get,
    path = "/v1/workspaces",
    tag = "workspace",
    responses(
        (status = 200, body = WorkspaceChoices),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workspace) async fn list(
    State(state): State<AppState>,
    user: SignedIn,
) -> Result<Json<WorkspaceChoices>, AppError> {
    let rows: Vec<Row> = sqlx::query_as(
        "select m.id, m.workspace_id, m.role, w.name, w.type as kind_of_institution, w.institution_kind,
                w.country_code, w.branding->>'institutionLogo' as logo,
                floor(extract(epoch from m.last_active_at) * 1000)::bigint as last_active_ms
           from workspace_member m join workspace w on w.id = m.workspace_id
          where m.user_id = $1 order by m.created_at asc",
    )
    .bind(&user.id)
    .fetch_all(&state.pool)
    .await?;
    // The one used last; of two used at the same moment, the one joined first.
    let current = rows
        .iter()
        .fold(None::<&Row>, |latest, row| match latest {
            Some(best) if row.last_active_ms <= best.last_active_ms => Some(best),
            _ => Some(row),
        })
        .map(|row| row.id.clone());
    let workspaces = rows
        .into_iter()
        .map(|row| WorkspaceChoice {
            active: current.as_deref() == Some(row.id.as_str()),
            role_label: role_label(&row.role),
            workspace_id: row.workspace_id,
            role: row.role,
            name: row.name,
            kind_of_institution: row.kind_of_institution,
            institution_kind: row.institution_kind,
            country_code: row.country_code,
            logo: row.logo,
        })
        .collect();
    Ok(Json(WorkspaceChoices { workspaces }))
}

/// Set up one more institution and move into it.
#[utoipa::path(
    post,
    path = "/v1/workspaces",
    tag = "workspace",
    request_body(content = Value, description = "The wizard's answers: identity, location, people, configuration, branding, plan"),
    responses(
        (status = 201, description = "The new institution", body = WorkspaceCreated),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "That address is taken", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 413, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workspace) async fn create(
    State(state): State<AppState>,
    user: SignedIn,
    objects: Objects,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<WorkspaceCreated>), Failure> {
    let workspace = onboarding::create(&state, &user, &objects, &body).await?;
    Ok((StatusCode::CREATED, Json(WorkspaceCreated { workspace })))
}

/// Work in this institution from now on.
#[utoipa::path(
    post,
    path = "/v1/workspaces/{id}/activate",
    tag = "workspace",
    params(("id" = String, Path, description = "The institution")),
    responses(
        (status = 200, body = Done),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "The account does not belong to that institution", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workspace) async fn activate(
    State(state): State<AppState>,
    user: SignedIn,
    Path(id): Path<String>,
) -> Result<Json<Done>, AppError> {
    record_id(&id)?;
    let updated = sqlx::query(
        "update workspace_member set last_active_at = now() at time zone 'utc'
          where user_id = $1 and workspace_id = $2",
    )
    .bind(&user.id)
    .bind(&id)
    .execute(&state.pool)
    .await?;
    if updated.rows_affected() == 0 {
        return Err(ApiError::not_found("You do not belong to that institution.").into());
    }
    Ok(Json(Done::ok()))
}
