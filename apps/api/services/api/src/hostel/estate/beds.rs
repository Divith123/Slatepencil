//! Beds: added to a room, changed or switched off, and removed.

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
    model::{HostelBuilding, building, owned_bed, owned_room},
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
        "bed-label-taken",
        format!("This room already has a bed {}.", escape_braces(label)),
    )
    .into()
}

/// Add a bed to a room. Its label is unique in the room, whatever the case.
#[utoipa::path(
    post,
    path = "/v1/hostel/beds",
    tag = "hostel",
    request_body(content = Value, description = "roomId, label"),
    responses(
        (status = 201, description = "The building the bed is in", body = HostelBuilding),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The room has a bed with that label", body = api_contract::Problem, content_type = "application/problem+json"),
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
    let kept = input::bed_body(&body)?;
    let label = kept.text("label").unwrap_or_default();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let building_id = owned_room(
        conn,
        &access.workspace_id,
        kept.text("roomId").unwrap_or_default(),
    )
    .await?;
    sqlx::query(
        "insert into hostel_bed (id, workspace_id, room_id, label) values ($1, $2, $3, $4)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&access.workspace_id)
    .bind(kept.text("roomId"))
    .bind(label)
    .execute(&mut *conn)
    .await
    .map_err(|error| {
        if is_unique_violation(&error) {
            label_taken(label)
        } else {
            error.into()
        }
    })?;
    let made = building(conn, &access.workspace_id, &building_id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(made)))
}

/// Change a bed, or switch it off. It is not switched off while someone sleeps in it.
#[utoipa::path(
    patch,
    path = "/v1/hostel/beds/{id}",
    tag = "hostel",
    params(("id" = String, Path, description = "The bed")),
    request_body(content = Value, description = "label?, active?"),
    responses(
        (status = 200, description = "The building the bed is in", body = HostelBuilding),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The label is taken, or a resident is still in it", body = api_contract::Problem, content_type = "application/problem+json"),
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
    let kept = input::bed_changes(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let building_id = owned_bed(conn, &access.workspace_id, &id).await?;
    if kept.flag("active") == Some(false) {
        refuse_while_occupied(
            conn,
            &access.workspace_id,
            Scope::Bed,
            &id,
            "Move or check out the resident of this bed before switching it off.",
        )
        .await?;
    }
    let (label, active) = (Patch::text(&kept, "label"), Patch::flag(&kept, "active"));
    sqlx::query(
        "update hostel_bed set
            label = case when $3 then $4 else label end,
            active = case when $5 then $6 else active end,
            updated_at = now() at time zone 'utc'
          where workspace_id = $1 and id = $2",
    )
    .bind(&access.workspace_id)
    .bind(&id)
    .bind(label.set)
    .bind(label.value)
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

/// Remove a bed that has never housed anyone.
#[utoipa::path(
    post,
    path = "/v1/hostel/beds/delete",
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
    owned_bed(conn, &access.workspace_id, id).await?;
    refuse_if_housed(
        conn,
        &access.workspace_id,
        Scope::Bed,
        id,
        "This bed has housed residents, so it can only be switched off.",
    )
    .await?;
    sqlx::query("delete from hostel_bed where workspace_id = $1 and id = $2")
        .bind(&access.workspace_id)
        .bind(id)
        .execute(&mut *conn)
        .await?;
    tx.commit().await?;
    Ok(Json(HostelDeleted { deleted: true }))
}
