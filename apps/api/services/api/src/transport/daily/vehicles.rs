//! The fleet: listed, added, changed and taken out.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_campus::transport::{VehicleFields, read_vehicle};
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::{Map, Value, json};
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::transport::{
    input,
    model::{
        TransportVehicle, VEHICLE_COLUMNS, VehicleRow, carries_children, vehicle, vehicle_missing,
    },
    policy::{TransportDelete, TransportEdit, TransportView},
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, pipe::Kept, record_id},
    state::AppState,
};

/// The fleet.
#[derive(Debug, Serialize, ToSchema)]
pub struct TransportVehicleList {
    /// The vehicles by name.
    pub vehicles: Vec<TransportVehicle>,
}

/// A vehicle or a route taken out.
#[derive(Debug, Serialize, ToSchema)]
pub struct TransportDeleted {
    /// Always true.
    pub deleted: bool,
}

/// The fleet.
#[utoipa::path(
    get,
    path = "/v1/transport/vehicles",
    tag = "transport",
    responses(
        (status = 200, body = TransportVehicleList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::transport) async fn list(
    State(state): State<AppState>,
    access: Permitted<TransportView>,
) -> Result<Json<TransportVehicleList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let rows: Vec<VehicleRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {VEHICLE_COLUMNS} from transport_vehicle v where v.workspace_id = $1 order by v.name, v.id"
    )))
    .bind(&access.workspace_id)
    .fetch_all(&mut *conn)
    .await?;
    let required = carries_children(conn, &access.workspace_id).await?;
    Ok(Json(TransportVehicleList {
        vehicles: rows.into_iter().map(|r| r.into_vehicle(required)).collect(),
    }))
}

/// What the vehicle says, laid over by what the request sent (`{ ...stored, ...definedOf(input) }`).
fn overlaid(stored: &Value, kept: &Kept) -> Map<String, Value> {
    let mut merged = stored.as_object().cloned().unwrap_or_default();
    if let Value::Object(sent) = kept.clone().into_value() {
        merged.extend(sent);
    }
    merged
}

async fn insert_or_update(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
    fields: &VehicleFields,
    creating: bool,
) -> Result<(), sqlx::Error> {
    let sql = if creating {
        "insert into transport_vehicle (id, workspace_id, name, registration_number, capacity, driver_name,
                driver_phone, attendant_name, accessible, active)
         values ($2, $1, $3, $4, $5, $6, $7, $8, $9, $10)"
    } else {
        "update transport_vehicle set name = $3, registration_number = $4, capacity = $5, driver_name = $6,
                driver_phone = $7, attendant_name = $8, accessible = $9, active = $10,
                updated_at = now() at time zone 'utc'
          where workspace_id = $1 and id = $2"
    };
    sqlx::query(sql)
        .bind(workspace)
        .bind(id)
        .bind(&fields.name)
        .bind(&fields.registration_number)
        .bind(i32::try_from(fields.capacity).unwrap_or(30))
        .bind(&fields.driver_name)
        .bind(&fields.driver_phone)
        .bind(&fields.attendant_name)
        .bind(fields.accessible)
        .bind(fields.active)
        .execute(conn)
        .await?;
    Ok(())
}

/// Add a vehicle to the fleet. Its registration is unique in the institution, whatever the case.
#[utoipa::path(
    post,
    path = "/v1/transport/vehicles",
    tag = "transport",
    request_body(content = Value, description = "name, registrationNumber; capacity? (1 to 999, 30 by default), driverName?, driverPhone?, attendantName?, accessible?, active?"),
    responses(
        (status = 201, body = TransportVehicle),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Another vehicle has that registration", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::transport) async fn create(
    State(state): State<AppState>,
    access: Permitted<TransportEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<TransportVehicle>), AppError> {
    let kept = input::vehicle_body(&body)?;
    let fields = read_vehicle(&overlaid(&json!({}), &kept)).map_err(ApiError::invalid)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let clash: bool = sqlx::query_scalar(
        "select exists (select 1 from transport_vehicle
                         where workspace_id = $1 and upper(registration_number) = $2)",
    )
    .bind(&access.workspace_id)
    .bind(&fields.registration_number)
    .fetch_one(&mut *conn)
    .await?;
    if clash {
        return Err(ApiError::conflict(
            "registration-taken",
            "Another vehicle already has that registration.",
        )
        .into());
    }
    let id = Uuid::new_v4().to_string();
    insert_or_update(conn, &access.workspace_id, &id, &fields, true).await?;
    let made = vehicle(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(made)))
}

/// What a stored vehicle says, in the form the reading rule takes.
async fn stored(conn: &mut PgConnection, workspace: &str, id: &str) -> Result<Value, AppError> {
    let row: Option<VehicleRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {VEHICLE_COLUMNS} from transport_vehicle v where v.workspace_id = $1 and v.id = $2 for update"
    )))
    .bind(workspace)
    .bind(id)
    .fetch_optional(conn)
    .await?;
    let v = row.ok_or_else(vehicle_missing)?.into_vehicle(false);
    Ok(json!({
        "name": v.name,
        "registrationNumber": v.registration_number,
        "capacity": v.capacity,
        "driverName": v.driver_name,
        "driverPhone": v.driver_phone,
        "attendantName": v.attendant_name,
        "accessible": v.accessible,
        "active": v.active,
    }))
}

/// Change a vehicle: only the fields sent are changed. It cannot have fewer seats than the busiest
/// route it runs carries riders.
#[utoipa::path(
    patch,
    path = "/v1/transport/vehicles/{id}",
    tag = "transport",
    params(("id" = String, Path, description = "The vehicle")),
    request_body(content = Value, description = "Any of name, registrationNumber, capacity, driverName, driverPhone, attendantName, accessible, active"),
    responses(
        (status = 200, body = TransportVehicle),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "A route it runs carries more riders than it would have seats", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::transport) async fn update(
    State(state): State<AppState>,
    access: Permitted<TransportEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<TransportVehicle>, AppError> {
    record_id(&id)?;
    let kept = input::vehicle_changes(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    // Held as seating holds it, so a rider cannot be seated between the count and the change.
    let current = stored(conn, &access.workspace_id, &id).await?;
    let fields = read_vehicle(&overlaid(&current, &kept)).map_err(ApiError::invalid)?;
    let busiest: Option<i64> = sqlx::query_scalar(
        "select count(a.id) from transport_route r
           left join transport_allocation a on a.route_id = r.id
          where r.vehicle_id = $1 group by r.id order by count(a.id) desc limit 1",
    )
    .bind(&id)
    .fetch_optional(&mut *conn)
    .await?;
    let riders = busiest.unwrap_or(0);
    if riders > fields.capacity {
        return Err(ApiError::conflict(
            "too-many-riders",
            format!(
                "A route it runs already carries {riders} riders, more than {} seats.",
                fields.capacity
            ),
        )
        .into());
    }
    insert_or_update(conn, &access.workspace_id, &id, &fields, false).await?;
    let changed = vehicle(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(changed))
}

/// Take a vehicle out of the fleet. The routes it ran are left without one.
#[utoipa::path(
    post,
    path = "/v1/transport/vehicles/delete",
    tag = "transport",
    request_body(content = Value, description = "id"),
    responses(
        (status = 200, body = TransportDeleted),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::transport) async fn remove(
    State(state): State<AppState>,
    access: Permitted<TransportDelete>,
    JsonBody(body): JsonBody,
) -> Result<Json<TransportDeleted>, AppError> {
    let kept = input::id_body(&body)?;
    let id = kept.text("id").unwrap_or_default();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let gone = sqlx::query("delete from transport_vehicle where workspace_id = $1 and id = $2")
        .bind(&access.workspace_id)
        .bind(id)
        .execute(tx.conn())
        .await?;
    if gone.rows_affected() == 0 {
        return Err(vehicle_missing());
    }
    tx.commit().await?;
    Ok(Json(TransportDeleted { deleted: true }))
}
