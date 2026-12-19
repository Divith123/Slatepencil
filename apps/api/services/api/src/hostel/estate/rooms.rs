//! Rooms: added with their beds, changed and removed.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_core::text::escape_braces;
use persistence::tenant::TenantTx;
use uuid::Uuid;

use crate::hostel::{
    estate::buildings::HostelDeleted,
    estate::lock::{Scope, refuse_if_housed, refuse_while_occupied},
    estate::patch::Patch,
    input,
    model::{HostelBuilding, building, owned_building, owned_room},
    policy::{HostelDelete, HostelEdit},
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::{JsonBody, record_id},
    state::AppState,
};

fn label_taken(label: &str) -> AppError {
    ApiError::conflict(
        "room-label-taken",
        format!("This building already has a room {}.", escape_braces(label)),
    )
    .into()
}

/// Add a room, with its beds when `beds` is sent. Its label is unique in the building, whatever the
/// case.
#[utoipa::path(
    post,
    path = "/v1/hostel/rooms",
    tag = "hostel",
    request_body(content = Value, description = "buildingId, label; floor?, beds? (0 to 20, numbered from 1), active?"),
    responses(
        (status = 201, description = "The building the room is in", body = HostelBuilding),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The building has a room with that label", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::hostel) async fn create(
    State(state): State<AppState>,
    access: Permitted<HostelEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<HostelBuilding>), AppError> {
    let kept = input::room_body(&body)?;
    let building_id = kept.text("buildingId").unwrap_or_default();
    let label = kept.text("label").unwrap_or_default();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    owned_building(conn, &access.workspace_id, building_id).await?;
    let room_id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into hostel_room (id, workspace_id, building_id, label, floor, active)
         values ($1, $2, $3, $4, $5, $6)",
    )
    .bind(&room_id)
    .bind(&access.workspace_id)
    .bind(building_id)
    .bind(label)
    .bind(
        kept.whole("floor")
            .and_then(|n| i32::try_from(n).ok())
            .unwrap_or(0),
    )
    .bind(kept.flag("active").unwrap_or(true))
    .execute(&mut *conn)
    .await
    .map_err(|error| {
        if is_unique_violation(&error) {
            label_taken(label)
        } else {
            error.into()
        }
    })?;
    for number in 1..=kept.whole("beds").unwrap_or(0) {
        sqlx::query(
            "insert into hostel_bed (id, workspace_id, room_id, label) values ($1, $2, $3, $4)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&access.workspace_id)
        .bind(&room_id)
        .bind(number.to_string())
        .execute(&mut *conn)
        .await?;
    }
    let made = building(conn, &access.workspace_id, building_id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(made)))
}

/// Change a room: only the fields sent are changed, and a room does not move buildings. It is not
/// switched off while someone sleeps in it.
#[utoipa::path(
    patch,
    path = "/v1/hostel/rooms/{id}",
    tag = "hostel",
    params(("id" = String, Path, description = "The room")),
    request_body(content = Value, description = "label?, floor?, active?"),
    responses(
        (status = 200, description = "The building the room is in", body = HostelBuilding),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The label is taken, or residents are still in it", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::hostel) async fn update(
    State(state): State<AppState>,
    access: Permitted<HostelEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<HostelBuilding>, AppError> {
    record_id(&id)?;
    let kept = input::room_changes(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let building_id = owned_room(conn, &access.workspace_id, &id).await?;
    if kept.flag("active") == Some(false) {
        refuse_while_occupied(
            conn,
            &access.workspace_id,
            Scope::Room,
            &id,
            "Move or check out the residents of this room before switching it off.",
        )
        .await?;
    }
    let (label, floor, active) = (
        Patch::text(&kept, "label"),
        Patch::whole(&kept, "floor"),
        Patch::flag(&kept, "active"),
    );
    sqlx::query(
        "update hostel_room set
            label = case when $3 then $4 else label end,
            floor = case when $5 then $6 else floor end,
            active = case when $7 then $8 else active end,
            updated_at = now() at time zone 'utc'
          where workspace_id = $1 and id = $2",
    )
    .bind(&access.workspace_id)
    .bind(&id)
    .bind(label.set)
    .bind(label.value)
    .bind(floor.set)
    .bind(floor.value)
    .bind(active.set)
    .bind(active.value)
    .execute(&mut *conn)
    .await
    .map_err(|error| {
        if is_unique_violation(&error) {
            label_taken(kept.text("label").unwrap_or_default())
        } else {
            error.into()
        }
    })?;
    let changed = building(conn, &access.workspace_id, &building_id).await?;
    tx.commit().await?;
    Ok(Json(changed))
}

/// Remove a room, with its beds, that has never housed anyone.
#[utoipa::path(
    post,
    path = "/v1/hostel/rooms/delete",
    tag = "hostel",
    request_body(content = Value, description = "id"),
    responses(
        (status = 200, body = HostelDeleted),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It has housed residents, so it can only be switched off", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::hostel) async fn remove(
    State(state): State<AppState>,
    access: Permitted<HostelDelete>,
    JsonBody(body): JsonBody,
) -> Result<Json<HostelDeleted>, AppError> {
    let kept = input::id_body(&body)?;
    let id = kept.text("id").unwrap_or_default();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    owned_room(conn, &access.workspace_id, id).await?;
    refuse_if_housed(
        conn,
        &access.workspace_id,
        Scope::Room,
        id,
        "This room has housed residents, so it can only be switched off.",
    )
    .await?;
    sqlx::query("delete from hostel_room where workspace_id = $1 and id = $2")
        .bind(&access.workspace_id)
        .bind(id)
        .execute(&mut *conn)
        .await?;
    tx.commit().await?;
    Ok(Json(HostelDeleted { deleted: true }))
}
