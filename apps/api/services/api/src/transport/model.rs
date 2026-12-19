//! What transport returns, and the reads its routes share.

use std::collections::HashMap;

use api_contract::ApiError;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::error::AppError;

/// `YYYY-MM-DD"T"HH24:MI:SS.MS"Z"`, how the legacy printed a timestamp (`toISOString`).
pub(super) const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#;

/// One bus, van or car.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TransportVehicle {
    /// The vehicle.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its registration number, upper case.
    pub registration_number: String,
    /// Seats.
    pub capacity: i32,
    /// The driver, or empty.
    pub driver_name: String,
    /// The driver's phone, or empty.
    pub driver_phone: String,
    /// A second adult on board, or empty. Schools carry children, so a vehicle without one is
    /// flagged.
    pub attendant_name: String,
    /// Whether it carries wheelchairs.
    pub accessible: bool,
    /// True for an institution that carries children, where an attendant is expected.
    pub attendant_required: bool,
    /// Whether it can be put on a route.
    pub active: bool,
}

#[derive(FromRow)]
pub(super) struct VehicleRow {
    id: String,
    name: String,
    registration_number: String,
    capacity: i32,
    driver_name: String,
    driver_phone: String,
    attendant_name: String,
    accessible: bool,
    active: bool,
}

impl VehicleRow {
    pub(super) fn into_vehicle(self, attendant_required: bool) -> TransportVehicle {
        TransportVehicle {
            id: self.id,
            name: self.name,
            registration_number: self.registration_number,
            capacity: self.capacity,
            driver_name: self.driver_name,
            driver_phone: self.driver_phone,
            attendant_name: self.attendant_name,
            accessible: self.accessible,
            attendant_required,
            active: self.active,
        }
    }
}

pub(super) const VEHICLE_COLUMNS: &str =
    "v.id, v.name, v.registration_number, v.capacity, v.driver_name,
        v.driver_phone, v.attendant_name, v.accessible, v.active";

/// A place the bus stops.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct TransportStop {
    /// The stop.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its place on the route, from 0.
    pub position: i32,
    /// When the bus is expected there in the morning, `HH:MM`.
    pub pickup_time: Option<String>,
    /// When the bus is expected there in the afternoon, `HH:MM`.
    pub drop_time: Option<String>,
}

/// One road, with its vehicle, its fee and its stops.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TransportRoute {
    /// The route.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its short code, upper case.
    pub code: String,
    /// The vehicle that runs it.
    pub vehicle_id: Option<String>,
    /// Its name.
    pub vehicle_name: Option<String>,
    /// Seats the vehicle has; none while the route has none.
    pub capacity: Option<i32>,
    /// The fee each month, in minor units.
    pub monthly_fee: i64,
    /// Whether it runs.
    pub active: bool,
    /// Its stops in order.
    pub stops: Vec<TransportStop>,
    /// Riders with a seat.
    pub student_count: i64,
}

#[derive(FromRow)]
struct RouteRow {
    id: String,
    name: String,
    code: String,
    vehicle_id: Option<String>,
    monthly_fee: i64,
    active: bool,
}

#[derive(FromRow)]
struct StopRow {
    route_id: String,
    id: String,
    name: String,
    position: i32,
    pickup_time: Option<String>,
    drop_time: Option<String>,
}

pub(super) fn route_missing() -> AppError {
    ApiError::not_found("That route is not on the road.").into()
}

pub(super) fn vehicle_missing() -> AppError {
    ApiError::not_found("That vehicle is not in the fleet.").into()
}

/// Whether this institution carries children, so each vehicle should have an attendant.
pub(super) async fn carries_children(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<bool, sqlx::Error> {
    let kind: Option<String> = sqlx::query_scalar("select type from workspace where id = $1")
        .bind(workspace)
        .fetch_optional(conn)
        .await?;
    Ok(kind.as_deref() == Some("school"))
}

/// One vehicle of this institution's fleet.
pub(super) async fn vehicle(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<TransportVehicle, AppError> {
    let row: Option<VehicleRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {VEHICLE_COLUMNS} from transport_vehicle v where v.workspace_id = $1 and v.id = $2"
    )))
    .bind(workspace)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    let required = carries_children(conn, workspace).await?;
    Ok(row.ok_or_else(vehicle_missing)?.into_vehicle(required))
}

/// The routes of this institution (or just `only`), by code, with their vehicle, riders and stops,
/// read for all at once.
pub(super) async fn routes(
    conn: &mut PgConnection,
    workspace: &str,
    only: Option<&str>,
) -> Result<Vec<TransportRoute>, sqlx::Error> {
    let rows: Vec<RouteRow> = sqlx::query_as(
        "select id, name, code, vehicle_id, monthly_fee, active from transport_route
          where workspace_id = $1 and ($2::text is null or id = $2) order by code, id",
    )
    .bind(workspace)
    .bind(only)
    .fetch_all(&mut *conn)
    .await?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
    let vehicles: HashMap<String, (String, i32)> = sqlx::query_as::<_, (String, String, i32)>(
        "select id, name, capacity from transport_vehicle where workspace_id = $1
              and id in (select vehicle_id from transport_route where id = any($2))",
    )
    .bind(workspace)
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .map(|(id, name, capacity)| (id, (name, capacity)))
    .collect();
    let riders: HashMap<String, i64> = sqlx::query_as::<_, (String, i64)>(
        "select route_id, count(*) from transport_allocation where route_id = any($1) group by route_id",
    )
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .collect();
    let stops: Vec<StopRow> = sqlx::query_as(
        "select route_id, id, name, position, left(pickup_time::text, 5) as pickup_time,
                left(drop_time::text, 5) as drop_time
           from transport_stop where route_id = any($1) order by position, id",
    )
    .bind(&ids)
    .fetch_all(conn)
    .await?;
    let mut stops_of: HashMap<String, Vec<TransportStop>> = HashMap::new();
    for stop in stops {
        stops_of
            .entry(stop.route_id)
            .or_default()
            .push(TransportStop {
                id: stop.id,
                name: stop.name,
                position: stop.position,
                pickup_time: stop.pickup_time,
                drop_time: stop.drop_time,
            });
    }
    Ok(rows
        .into_iter()
        .map(|row| {
            let bus = row.vehicle_id.as_ref().and_then(|id| vehicles.get(id));
            TransportRoute {
                vehicle_name: bus.map(|(name, _)| name.clone()),
                capacity: bus.map(|(_, capacity)| *capacity),
                stops: stops_of.remove(&row.id).unwrap_or_default(),
                student_count: riders.get(&row.id).copied().unwrap_or(0),
                id: row.id,
                name: row.name,
                code: row.code,
                vehicle_id: row.vehicle_id,
                monthly_fee: row.monthly_fee,
                active: row.active,
            }
        })
        .collect())
}

/// One route of this institution.
pub(super) async fn route(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<TransportRoute, AppError> {
    routes(conn, workspace, Some(id))
        .await?
        .into_iter()
        .next()
        .ok_or_else(route_missing)
}
