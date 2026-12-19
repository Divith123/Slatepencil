//! Buildings: listed with their rooms and beds, added, changed and removed. A bed that has housed
//! anyone is never deleted, only switched off, and nothing is switched off while someone sleeps in
//! it, so the history of who slept where cannot be lost to a tidy-up.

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

use crate::hostel::{
    estate::lock::{Scope, refuse_if_housed, refuse_while_occupied},
    estate::patch::Patch,
    input,
    model::{self, HostelBuilding, building, owned_building},
    policy::{HostelDelete, HostelEdit, HostelView},
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::{JsonBody, record_id},
    state::AppState,
};

/// The buildings of the hostel.
#[derive(Debug, Serialize, ToSchema)]
pub struct HostelBuildingList {
    /// Buildings by name, each with its rooms, beds and who is in each bed.
    pub buildings: Vec<HostelBuilding>,
}

/// Something taken out of the hostel.
#[derive(Debug, Serialize, ToSchema)]
pub struct HostelDeleted {
    /// Always true.
    pub deleted: bool,
}

fn code_taken(code: &str) -> AppError {
    ApiError::conflict(
        "building-code-taken",
        format!(
            "Another building already uses the code {}.",
            domain_core::text::escape_braces(code)
        ),
    )
    .into()
}

/// Buildings with their rooms, beds and who is in each bed.
#[utoipa::path(
    get,
    path = "/v1/hostel/buildings",
    tag = "hostel",
    responses(
        (status = 200, body = HostelBuildingList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::hostel) async fn list(
    State(state): State<AppState>,
    access: Permitted<HostelView>,
) -> Result<Json<HostelBuildingList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let buildings = model::buildings(tx.conn(), &access.workspace_id, None).await?;
    Ok(Json(HostelBuildingList { buildings }))
}

/// Add a building. Its code is unique in the institution, whatever the case.
#[utoipa::path(
    post,
    path = "/v1/hostel/buildings",
    tag = "hostel",
    request_body(content = Value, description = "name, code; wardenName?, wardenPhone?, active?"),
    responses(
        (status = 201, body = HostelBuilding),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Another building uses the code", body = api_contract::Problem, content_type = "application/problem+json"),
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
    let kept = input::building_body(&body)?;
    let text = |name: &str| kept.text(name).unwrap_or_default();
    let code = text("code");
    let id = Uuid::new_v4().to_string();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    sqlx::query(
        "insert into hostel_building (id, workspace_id, name, code, warden_name, warden_phone, active)
         values ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(text("name"))
    .bind(code.to_uppercase())
    .bind(text("wardenName"))
    .bind(text("wardenPhone"))
    .bind(kept.flag("active").unwrap_or(true))
    .execute(&mut *conn)
    .await
    .map_err(|error| {
        if is_unique_violation(&error) {
            code_taken(code)
        } else {
            error.into()
        }
    })?;
    let made = building(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(made)))
}

/// Change a building: only the fields sent are changed. It is not switched off while someone
/// sleeps in it.
#[utoipa::path(
    patch,
    path = "/v1/hostel/buildings/{id}",
    tag = "hostel",
    params(("id" = String, Path, description = "The building")),
    request_body(content = Value, description = "name?, code?, wardenName?, wardenPhone?, active?"),
    responses(
        (status = 200, body = HostelBuilding),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The code is taken, or residents are still in it", body = api_contract::Problem, content_type = "application/problem+json"),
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
    let kept = input::building_changes(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    owned_building(conn, &access.workspace_id, &id).await?;
    if kept.flag("active") == Some(false) {
        refuse_while_occupied(
            conn,
            &access.workspace_id,
            Scope::Building,
            &id,
            "Move or check out the residents of this building before switching it off.",
        )
        .await?;
    }
    let (name, code) = (Patch::text(&kept, "name"), Patch::upper(&kept, "code"));
    let (warden, phone) = (
        Patch::text(&kept, "wardenName"),
        Patch::text(&kept, "wardenPhone"),
    );
    let active = Patch::flag(&kept, "active");
    sqlx::query(
        "update hostel_building set
            name = case when $3 then $4 else name end,
            code = case when $5 then $6 else code end,
            warden_name = case when $7 then $8 else warden_name end,
            warden_phone = case when $9 then $10 else warden_phone end,
            active = case when $11 then $12 else active end,
            updated_at = now() at time zone 'utc'
          where workspace_id = $1 and id = $2",
    )
    .bind(&access.workspace_id)
    .bind(&id)
    .bind(name.set)
    .bind(name.value)
    .bind(code.set)
    .bind(code.value)
    .bind(warden.set)
    .bind(warden.value)
    .bind(phone.set)
    .bind(phone.value)
    .bind(active.set)
    .bind(active.value)
    .execute(&mut *conn)
    .await
    .map_err(|error| {
        if is_unique_violation(&error) {
            code_taken(kept.text("code").unwrap_or_default())
        } else {
            error.into()
        }
    })?;
    let changed = building(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(changed))
}

/// Remove a building that has never housed anyone.
#[utoipa::path(
    post,
    path = "/v1/hostel/buildings/delete",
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
    owned_building(conn, &access.workspace_id, id).await?;
    refuse_if_housed(
        conn,
        &access.workspace_id,
        Scope::Building,
        id,
        "This building has housed residents, so it can only be switched off.",
    )
    .await?;
    sqlx::query("delete from hostel_building where workspace_id = $1 and id = $2")
        .bind(&access.workspace_id)
        .bind(id)
        .execute(&mut *conn)
        .await?;
    tx.commit().await?;
    Ok(Json(HostelDeleted { deleted: true }))
}
