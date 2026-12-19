//! The roads: routes listed with their stops and riders, laid, changed and taken off the road.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_campus::transport::{RouteFields, read_route};
use domain_core::text::escape_braces;
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::{Map, Value, json};
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::transport::{
    daily::vehicles::TransportDeleted,
    input,
    model::{self, TransportRoute, route_missing, vehicle_missing},
    network::stops::write_stops,
    policy::{TransportDelete, TransportEdit, TransportView},
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Field, JsonBody, pipe::Kept, record_id},
    state::AppState,
};

/// The routes.
#[derive(Debug, Serialize, ToSchema)]
pub struct TransportRouteList {
    /// The routes by code.
    pub routes: Vec<TransportRoute>,
}

/// Routes with their stops and how many sit on each.
#[utoipa::path(
    get,
    path = "/v1/transport/routes",
    tag = "transport",
    responses(
        (status = 200, body = TransportRouteList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::transport) async fn list(
    State(state): State<AppState>,
    access: Permitted<TransportView>,
) -> Result<Json<TransportRouteList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let routes = model::routes(tx.conn(), &access.workspace_id, None).await?;
    Ok(Json(TransportRouteList { routes }))
}

/// The vehicle must be this institution's and, for a route that exists, have a seat for everyone
/// already riding.
async fn check_vehicle(
    conn: &mut PgConnection,
    workspace: &str,
    vehicle: Option<&str>,
    route: Option<&str>,
) -> Result<(), AppError> {
    let Some(vehicle) = vehicle else {
        return Ok(());
    };
    let bus: Option<(i32, String)> = sqlx::query_as(
        "select capacity, name from transport_vehicle where workspace_id = $1 and id = $2",
    )
    .bind(workspace)
    .bind(vehicle)
    .fetch_optional(&mut *conn)
    .await?;
    let (capacity, name) = bus.ok_or_else(vehicle_missing)?;
    let Some(route) = route else {
        return Ok(());
    };
    let seated: i64 =
        sqlx::query_scalar("select count(*) from transport_allocation where route_id = $1")
            .bind(route)
            .fetch_one(conn)
            .await?;
    if seated > i64::from(capacity) {
        return Err(ApiError::conflict(
            "vehicle-too-small",
            format!(
                "{} has {capacity} seats and this route already carries {seated}.",
                escape_braces(&name)
            ),
        )
        .into());
    }
    Ok(())
}

fn overlaid(stored: &Value, kept: &Kept) -> Map<String, Value> {
    let mut merged = stored.as_object().cloned().unwrap_or_default();
    if let Value::Object(sent) = kept.clone().into_value() {
        merged.extend(sent);
    }
    merged
}

async fn write(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
    fields: &RouteFields,
    creating: bool,
) -> Result<(), sqlx::Error> {
    let sql = if creating {
        "insert into transport_route (id, workspace_id, name, code, vehicle_id, monthly_fee, active)
         values ($2, $1, $3, $4, $5, $6, $7)"
    } else {
        "update transport_route set name = $3, code = $4, vehicle_id = $5, monthly_fee = $6, active = $7,
                updated_at = now() at time zone 'utc'
          where workspace_id = $1 and id = $2"
    };
    sqlx::query(sql)
        .bind(workspace)
        .bind(id)
        .bind(&fields.name)
        .bind(&fields.code)
        .bind(&fields.vehicle_id)
        .bind(fields.monthly_fee)
        .bind(fields.active)
        .execute(conn)
        .await?;
    Ok(())
}

/// Lay a new route, with its stops. Its code is unique in the institution, whatever the case.
#[utoipa::path(
    post,
    path = "/v1/transport/routes",
    tag = "transport",
    request_body(content = Value, description = "name, code; vehicleId?, monthlyFee? (minor units), active?, stops? (at most 40: name?, pickupTime?, dropTime?)"),
    responses(
        (status = 201, body = TransportRoute),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "The vehicle is not in the fleet", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Another route uses the code", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::transport) async fn create(
    State(state): State<AppState>,
    access: Permitted<TransportEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<TransportRoute>), AppError> {
    let kept = input::route_body(&body)?;
    let fields = read_route(&overlaid(&json!({}), &kept)).map_err(ApiError::invalid)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    check_vehicle(
        conn,
        &access.workspace_id,
        fields.vehicle_id.as_deref(),
        None,
    )
    .await?;
    let clash: bool = sqlx::query_scalar(
        "select exists (select 1 from transport_route where workspace_id = $1 and upper(code) = $2)",
    )
    .bind(&access.workspace_id)
    .bind(&fields.code)
    .fetch_one(&mut *conn)
    .await?;
    if clash {
        return Err(ApiError::conflict(
            "route-code-taken",
            "Another route already uses that code.",
        )
        .into());
    }
    let id = Uuid::new_v4().to_string();
    write(conn, &access.workspace_id, &id, &fields, true).await?;
    write_stops(conn, &id, &access.workspace_id, kept.0.get("stops")).await?;
    let made = model::route(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(made)))
}

/// What a stored route says, in the form the reading rule takes.
async fn stored(conn: &mut PgConnection, workspace: &str, id: &str) -> Result<Value, AppError> {
    let row: Option<(String, String, Option<String>, i64, bool)> = sqlx::query_as(
        "select name, code, vehicle_id, monthly_fee, active from transport_route
          where workspace_id = $1 and id = $2 for update",
    )
    .bind(workspace)
    .bind(id)
    .fetch_optional(conn)
    .await?;
    let (name, code, vehicle_id, monthly_fee, active) = row.ok_or_else(route_missing)?;
    Ok(json!({
        "name": name, "code": code, "vehicleId": vehicle_id, "monthlyFee": monthly_fee, "active": active,
    }))
}

/// Change a route and its stops: only the fields sent are changed, and the stops only when `stops`
/// is sent.
#[utoipa::path(
    patch,
    path = "/v1/transport/routes/{id}",
    tag = "transport",
    params(("id" = String, Path, description = "The route")),
    request_body(content = Value, description = "Any of name, code, vehicleId, monthlyFee, active, stops"),
    responses(
        (status = 200, body = TransportRoute),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The vehicle has fewer seats than the route carries riders", body = api_contract::Problem, content_type = "application/problem+json"),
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
) -> Result<Json<TransportRoute>, AppError> {
    record_id(&id)?;
    let kept = input::route_changes(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let current = stored(conn, &access.workspace_id, &id).await?;
    let fields = read_route(&overlaid(&current, &kept)).map_err(ApiError::invalid)?;
    check_vehicle(
        conn,
        &access.workspace_id,
        fields.vehicle_id.as_deref(),
        Some(&id),
    )
    .await?;
    write(conn, &access.workspace_id, &id, &fields, false).await?;
    if !matches!(kept.field("stops"), Field::Missing) {
        write_stops(conn, &id, &access.workspace_id, kept.0.get("stops")).await?;
    }
    let changed = model::route(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(changed))
}

/// Take a route off the road, with every seat on it.
#[utoipa::path(
    post,
    path = "/v1/transport/routes/delete",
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
    let gone = sqlx::query("delete from transport_route where workspace_id = $1 and id = $2")
        .bind(&access.workspace_id)
        .bind(id)
        .execute(tx.conn())
        .await?;
    if gone.rows_affected() == 0 {
        return Err(route_missing());
    }
    tx.commit().await?;
    Ok(Json(TransportDeleted { deleted: true }))
}
