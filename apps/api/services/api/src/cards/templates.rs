//! The look and length of each kind of card.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    history::events::log_event,
    input,
    model::{CardTemplate, TEMPLATE_COLUMNS},
    policy::{CardsEdit, CardsView},
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, Params, record_id},
    shared::workspace_now,
    state::AppState,
};

/// The card templates.
#[derive(Debug, Serialize, ToSchema)]
pub struct CardTemplateList {
    /// By kind of holder, then name.
    pub templates: Vec<CardTemplate>,
}

fn no_template() -> AppError {
    ApiError::not_found("That template does not exist.").into()
}

/// The card templates, retired ones only when asked for.
#[utoipa::path(
    get,
    path = "/v1/cards/templates",
    tag = "cards",
    params(("retired" = Option<String>, Query, description = "true to include templates that are no longer used")),
    responses(
        (status = 200, body = CardTemplateList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn templates(
    State(state): State<AppState>,
    access: Permitted<CardsView>,
    params: Params,
) -> Result<Json<CardTemplateList>, AppError> {
    let query = input::query(&params, input::retired_query)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let templates = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {TEMPLATE_COLUMNS} from card_template
          where workspace_id = $1 and ($2 or retired_at is null) order by holder, name, id"
    )))
    .bind(&access.workspace_id)
    .bind(query.text("retired") == Some("true"))
    .fetch_all(tx.conn())
    .await?;
    Ok(Json(CardTemplateList { templates }))
}

/// Add a card template.
#[utoipa::path(
    post,
    path = "/v1/cards/templates",
    tag = "cards",
    request_body(content = Value, description = "name, holder, validMonths, accent; footer?"),
    responses(
        (status = 201, body = CardTemplate),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn add_template(
    State(state): State<AppState>,
    access: Permitted<CardsEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<CardTemplate>), AppError> {
    let kept = input::template_body(&body)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let day = workspace_now::today(conn, workspace).await?;
    let template: CardTemplate = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "insert into card_template (id, workspace_id, name, holder, valid_months, footer, accent, actor_id, actor_name)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9) returning {TEMPLATE_COLUMNS}"
    )))
    .bind(Uuid::new_v4().to_string())
    .bind(workspace)
    .bind(kept.text("name"))
    .bind(kept.text("holder"))
    .bind(kept.whole("validMonths").and_then(|n| i32::try_from(n).ok()))
    .bind(kept.text("footer").unwrap_or_default())
    .bind(kept.text("accent"))
    .bind(&access.user.id)
    .bind(&access.user.name)
    .fetch_one(&mut *conn)
    .await?;
    log_event(
        conn,
        &access,
        &day,
        "template.saved",
        &format!("The template {} was added.", template.name),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(template)))
}

/// Change a template for the cards made from now on; a card already made keeps the look it was
/// made with.
#[utoipa::path(
    put,
    path = "/v1/cards/templates/{id}",
    tag = "cards",
    params(("id" = String, Path, description = "The template")),
    request_body(content = Value, description = "name, holder, validMonths, accent; footer?"),
    responses(
        (status = 200, body = CardTemplate),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn save_template(
    State(state): State<AppState>,
    access: Permitted<CardsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<CardTemplate>, AppError> {
    record_id(&id)?;
    let kept = input::template_body(&body)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let day = workspace_now::today(conn, workspace).await?;
    let template: CardTemplate = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "update card_template set name = $3, holder = $4, valid_months = $5, footer = $6, accent = $7,
                actor_id = $8, actor_name = $9, updated_at = now() at time zone 'utc'
          where workspace_id = $1 and id = $2 returning {TEMPLATE_COLUMNS}"
    )))
    .bind(workspace)
    .bind(&id)
    .bind(kept.text("name"))
    .bind(kept.text("holder"))
    .bind(kept.whole("validMonths").and_then(|n| i32::try_from(n).ok()))
    .bind(kept.text("footer").unwrap_or_default())
    .bind(kept.text("accent"))
    .bind(&access.user.id)
    .bind(&access.user.name)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(no_template)?;
    log_event(
        conn,
        &access,
        &day,
        "template.saved",
        &format!("The template {} was changed.", template.name),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(template))
}

async fn set_retired(
    state: &AppState,
    access: &Access,
    id: &str,
    retired: bool,
) -> Result<Json<CardTemplate>, AppError> {
    record_id(id)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let day = workspace_now::today(conn, workspace).await?;
    let template: CardTemplate = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "update card_template
            set retired_at = case when $3 then now() at time zone 'utc' else null end,
                updated_at = now() at time zone 'utc'
          where workspace_id = $1 and id = $2 returning {TEMPLATE_COLUMNS}"
    )))
    .bind(workspace)
    .bind(id)
    .bind(retired)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(no_template)?;
    let summary = if retired {
        format!("The template {} is no longer used.", template.name)
    } else {
        format!("The template {} is used again.", template.name)
    };
    log_event(conn, access, &day, "template.retired", &summary).await?;
    tx.commit().await?;
    Ok(Json(template))
}

/// Stop using a template.
#[utoipa::path(
    post,
    path = "/v1/cards/templates/{id}/retire",
    tag = "cards",
    params(("id" = String, Path, description = "The template")),
    responses(
        (status = 200, body = CardTemplate),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn retire_template(
    State(state): State<AppState>,
    access: Permitted<CardsEdit>,
    Path(id): Path<String>,
) -> Result<Json<CardTemplate>, AppError> {
    set_retired(&state, &access, &id, true).await
}

/// Use a retired template again.
#[utoipa::path(
    post,
    path = "/v1/cards/templates/{id}/restore",
    tag = "cards",
    params(("id" = String, Path, description = "The template")),
    responses(
        (status = 200, body = CardTemplate),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn restore_template(
    State(state): State<AppState>,
    access: Permitted<CardsEdit>,
    Path(id): Path<String>,
) -> Result<Json<CardTemplate>, AppError> {
    set_retired(&state, &access, &id, false).await
}
