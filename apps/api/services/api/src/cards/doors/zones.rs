//! The doors a card can open.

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

use crate::cards::{
    history::events::log_event,
    input,
    model::{CardZone, ZONE_COLUMNS},
    policy::{CardsEdit, CardsView},
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::{Access, Permitted},
    http::{JsonBody, Params, record_id},
    shared::workspace_now,
    state::AppState,
};

/// The zones a card can open.
#[derive(Debug, Serialize, ToSchema)]
pub struct CardZoneList {
    /// By name.
    pub zones: Vec<CardZone>,
}

fn no_zone() -> AppError {
    ApiError::not_found("That zone does not exist.").into()
}

fn taken(error: sqlx::Error) -> AppError {
    if is_unique_violation(&error) {
        ApiError::conflict("zone-exists", "A zone with that name exists already.").into()
    } else {
        error.into()
    }
}

/// The zones a card can open, retired ones only when asked for.
#[utoipa::path(
    get,
    path = "/v1/cards/zones",
    tag = "cards",
    params(("retired" = Option<String>, Query, description = "true to include zones that are no longer used")),
    responses(
        (status = 200, body = CardZoneList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::cards) async fn zones(
    State(state): State<AppState>,
    access: Permitted<CardsView>,
    params: Params,
) -> Result<Json<CardZoneList>, AppError> {
    let query = input::query(&params, input::retired_query)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let zones = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {ZONE_COLUMNS} from card_zone
          where workspace_id = $1 and ($2 or retired_at is null) order by name, id"
    )))
    .bind(&access.workspace_id)
    .bind(query.text("retired") == Some("true"))
    .fetch_all(tx.conn())
    .await?;
    Ok(Json(CardZoneList { zones }))
}

/// Add a zone.
#[utoipa::path(
    post,
    path = "/v1/cards/zones",
    tag = "cards",
    request_body(content = Value, description = "name, defaultFor, open"),
    responses(
        (status = 201, body = CardZone),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "A zone with that name exists already", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::cards) async fn add_zone(
    State(state): State<AppState>,
    access: Permitted<CardsEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<CardZone>), AppError> {
    let kept = input::zone_body(&body)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let day = workspace_now::today(conn, workspace).await?;
    let zone: CardZone = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "insert into card_zone (id, workspace_id, name, default_for, open, actor_id, actor_name)
         values ($1, $2, $3, $4, $5, $6, $7) returning {ZONE_COLUMNS}"
    )))
    .bind(Uuid::new_v4().to_string())
    .bind(workspace)
    .bind(kept.text("name"))
    .bind(kept.text("defaultFor"))
    .bind(kept.boolean("open"))
    .bind(&access.user.id)
    .bind(&access.user.name)
    .fetch_one(&mut *conn)
    .await
    .map_err(taken)?;
    log_event(
        conn,
        &access,
        &day,
        "zone.saved",
        &format!("The zone {} was added.", zone.name),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(zone)))
}

/// Change a zone. Closing it turns every card away there at once, and opening it lets them in again.
#[utoipa::path(
    put,
    path = "/v1/cards/zones/{id}",
    tag = "cards",
    params(("id" = String, Path, description = "The zone")),
    request_body(content = Value, description = "name, defaultFor, open"),
    responses(
        (status = 200, body = CardZone),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "A zone with that name exists already", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::cards) async fn save_zone(
    State(state): State<AppState>,
    access: Permitted<CardsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<CardZone>, AppError> {
    record_id(&id)?;
    let kept = input::zone_body(&body)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let day = workspace_now::today(conn, workspace).await?;
    let zone: CardZone = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "update card_zone set name = $3, default_for = $4, open = $5, actor_id = $6, actor_name = $7,
                updated_at = now() at time zone 'utc'
          where workspace_id = $1 and id = $2 returning {ZONE_COLUMNS}"
    )))
    .bind(workspace)
    .bind(&id)
    .bind(kept.text("name"))
    .bind(kept.text("defaultFor"))
    .bind(kept.boolean("open"))
    .bind(&access.user.id)
    .bind(&access.user.name)
    .fetch_optional(&mut *conn)
    .await
    .map_err(taken)?
    .ok_or_else(no_zone)?;
    let closed = if zone.open {
        ""
    } else {
        " and is closed to cards"
    };
    log_event(
        conn,
        &access,
        &day,
        "zone.saved",
        &format!("The zone {} was changed{closed}.", zone.name),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(zone))
}

async fn set_retired(
    state: &AppState,
    access: &Access,
    id: &str,
    retired: bool,
) -> Result<Json<CardZone>, AppError> {
    record_id(id)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let day = workspace_now::today(conn, workspace).await?;
    let zone: CardZone = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "update card_zone
            set retired_at = case when $3 then now() at time zone 'utc' else null end,
                updated_at = now() at time zone 'utc'
          where workspace_id = $1 and id = $2 returning {ZONE_COLUMNS}"
    )))
    .bind(workspace)
    .bind(id)
    .bind(retired)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(no_zone)?;
    let summary = if retired {
        format!("The zone {} is no longer used.", zone.name)
    } else {
        format!("The zone {} is used again.", zone.name)
    };
    log_event(conn, access, &day, "zone.retired", &summary).await?;
    tx.commit().await?;
    Ok(Json(zone))
}

/// Stop using a zone.
#[utoipa::path(
    post,
    path = "/v1/cards/zones/{id}/retire",
    tag = "cards",
    params(("id" = String, Path, description = "The zone")),
    responses(
        (status = 200, body = CardZone),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::cards) async fn retire_zone(
    State(state): State<AppState>,
    access: Permitted<CardsEdit>,
    Path(id): Path<String>,
) -> Result<Json<CardZone>, AppError> {
    set_retired(&state, &access, &id, true).await
}

/// Use a retired zone again.
#[utoipa::path(
    post,
    path = "/v1/cards/zones/{id}/restore",
    tag = "cards",
    params(("id" = String, Path, description = "The zone")),
    responses(
        (status = 200, body = CardZone),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::cards) async fn restore_zone(
    State(state): State<AppState>,
    access: Permitted<CardsEdit>,
    Path(id): Path<String>,
) -> Result<Json<CardZone>, AppError> {
    set_retired(&state, &access, &id, false).await
}
