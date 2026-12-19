//! Who has a seat on which route, and at which stop.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_core::{names::full_name, text::escape_braces};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::transport::{
    input,
    model::route_missing,
    policy::{TransportEdit, TransportView},
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::{JsonBody, Page, PageBounds, Params, query_object, record_id},
    state::AppState,
};

/// A seat: a student on a route, at a stop.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TransportAllocation {
    /// The seat.
    pub id: String,
    /// The route.
    pub route_id: String,
    /// Its name.
    pub route_name: String,
    /// The student.
    pub student_id: String,
    /// Their name.
    pub student_name: String,
    /// Their admission number, or empty.
    pub admission_number: String,
    /// Their class, or empty.
    pub class_name: String,
    /// The stop they get on and off at, if one was chosen.
    pub stop_id: Option<String>,
    /// Its name.
    pub stop_name: Option<String>,
}

#[derive(FromRow)]
struct SeatRow {
    id: String,
    route_id: String,
    route_name: String,
    student_id: String,
    first_name: String,
    last_name: String,
    admission_number: Option<String>,
    class_name: Option<String>,
    stop_id: Option<String>,
    stop_name: Option<String>,
}

impl SeatRow {
    fn into_seat(self) -> TransportAllocation {
        TransportAllocation {
            student_name: full_name(&self.first_name, Some(&self.last_name)),
            admission_number: self.admission_number.unwrap_or_default(),
            class_name: self.class_name.unwrap_or_default(),
            id: self.id,
            route_id: self.route_id,
            route_name: self.route_name,
            student_id: self.student_id,
            stop_id: self.stop_id,
            stop_name: self.stop_name,
        }
    }
}

const SEAT_SELECT: &str =
    "select a.id, a.route_id, r.name as route_name, a.student_id, s.first_name, s.last_name,
        s.admission_number, c.name as class_name, a.stop_id, st.name as stop_name
   from transport_allocation a
   join student s on s.id = a.student_id
   join transport_route r on r.id = a.route_id
   left join transport_stop st on st.id = a.stop_id
   left join school_class c on c.id = s.class_id";

/// A page of seats.
#[derive(Debug, Serialize, ToSchema)]
pub struct TransportAllocationList {
    /// The seats on this page: by route code, then admission number.
    pub allocations: Vec<TransportAllocation>,
    /// How many match in all.
    pub total: i64,
}

/// Who sits where, by route or person.
#[utoipa::path(
    get,
    path = "/v1/transport/allocations",
    tag = "transport",
    params(
        ("routeId" = Option<String>, Query, description = "Only this route"),
        ("studentId" = Option<String>, Query, description = "Only this student"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = TransportAllocationList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::transport) async fn list(
    State(state): State<AppState>,
    access: Permitted<TransportView>,
    params: Params,
) -> Result<Json<TransportAllocationList>, AppError> {
    let query = input::allocations_query(&query_object(&params))?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let filter = "a.workspace_id = $1 and ($2::text is null or a.route_id = $2)
        and ($3::text is null or a.student_id = $3)";
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let rows: Vec<SeatRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SEAT_SELECT} where {filter} order by r.code, s.admission_number, a.id limit $4 offset $5"
    )))
    .bind(&access.workspace_id)
    .bind(query.text("routeId"))
    .bind(query.text("studentId"))
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from transport_allocation a where {filter}"
    )))
    .bind(&access.workspace_id)
    .bind(query.text("routeId"))
    .bind(query.text("studentId"))
    .fetch_one(conn)
    .await?;
    Ok(Json(TransportAllocationList {
        allocations: rows.into_iter().map(SeatRow::into_seat).collect(),
        total,
    }))
}

fn already_seated() -> AppError {
    ApiError::conflict("already-seated", "They already have a seat on this route.").into()
}

/// The vehicle of the route, held so two desks cannot both take its last seat, and refused when it
/// is full.
async fn hold_vehicle(conn: &mut PgConnection, vehicle: &str, route: &str) -> Result<(), AppError> {
    let bus: Option<(i32, String)> =
        sqlx::query_as("select capacity, name from transport_vehicle where id = $1 for update")
            .bind(vehicle)
            .fetch_optional(&mut *conn)
            .await?;
    let seated: i64 =
        sqlx::query_scalar("select count(*) from transport_allocation where route_id = $1")
            .bind(route)
            .fetch_one(conn)
            .await?;
    if let Some((capacity, name)) = bus
        && seated >= i64::from(capacity)
    {
        return Err(ApiError::conflict(
            "vehicle-full",
            format!(
                "{} is full: all {capacity} seats are taken.",
                escape_braces(&name)
            ),
        )
        .into());
    }
    Ok(())
}

/// Give a student a seat on a route: one seat each, at one of the route's stops.
#[utoipa::path(
    post,
    path = "/v1/transport/allocations",
    tag = "transport",
    request_body(content = Value, description = "routeId, studentId; stopId?"),
    responses(
        (status = 201, body = TransportAllocation),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "They already have a seat on the route, or the vehicle is full", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::transport) async fn attach(
    State(state): State<AppState>,
    access: Permitted<TransportEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<TransportAllocation>), AppError> {
    let kept = input::attach_body(&body)?;
    let (route, student) = (
        kept.text("routeId").unwrap_or_default(),
        kept.text("studentId").unwrap_or_default(),
    );
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let vehicle: Option<Option<String>> = sqlx::query_scalar(
        "select vehicle_id from transport_route where workspace_id = $1 and id = $2",
    )
    .bind(&access.workspace_id)
    .bind(route)
    .fetch_optional(&mut *conn)
    .await?;
    let vehicle = vehicle.ok_or_else(route_missing)?;
    let known: bool = sqlx::query_scalar(
        "select exists (select 1 from student where workspace_id = $1 and id = $2)",
    )
    .bind(&access.workspace_id)
    .bind(student)
    .fetch_one(&mut *conn)
    .await?;
    if !known {
        return Err(ApiError::not_found("That person is not on the register.").into());
    }
    if let Some(stop) = kept.text("stopId") {
        let on: Option<String> =
            sqlx::query_scalar("select route_id from transport_stop where id = $1")
                .bind(stop)
                .fetch_optional(&mut *conn)
                .await?;
        if on.as_deref() != Some(route) {
            return Err(ApiError::invalid("That stop is not on this route.").into());
        }
    }
    let clash: bool = sqlx::query_scalar(
        "select exists (select 1 from transport_allocation where route_id = $1 and student_id = $2)",
    )
    .bind(route)
    .bind(student)
    .fetch_one(&mut *conn)
    .await?;
    if clash {
        return Err(already_seated());
    }
    if let Some(vehicle) = &vehicle {
        hold_vehicle(conn, vehicle, route).await?;
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into transport_allocation (id, workspace_id, route_id, student_id, stop_id)
         values ($1, $2, $3, $4, $5)",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(route)
    .bind(student)
    .bind(kept.text("stopId"))
    .execute(&mut *conn)
    .await
    .map_err(|error| {
        if is_unique_violation(&error) {
            already_seated()
        } else {
            error.into()
        }
    })?;
    let made: SeatRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SEAT_SELECT} where a.workspace_id = $1 and a.id = $2"
    )))
    .bind(&access.workspace_id)
    .bind(&id)
    .fetch_one(conn)
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(made.into_seat())))
}

/// A seat given up.
#[derive(Debug, Serialize, ToSchema)]
pub struct TransportDetached {
    /// Always true.
    pub detached: bool,
}

/// Take a student off a route.
#[utoipa::path(
    post,
    path = "/v1/transport/allocations/{id}/detach",
    tag = "transport",
    params(("id" = String, Path, description = "The seat")),
    responses(
        (status = 200, body = TransportDetached),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::transport) async fn detach(
    State(state): State<AppState>,
    access: Permitted<TransportEdit>,
    Path(id): Path<String>,
) -> Result<Json<TransportDetached>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let gone = sqlx::query("delete from transport_allocation where workspace_id = $1 and id = $2")
        .bind(&access.workspace_id)
        .bind(&id)
        .execute(tx.conn())
        .await?;
    if gone.rows_affected() == 0 {
        return Err(ApiError::not_found("That seat is not on any route.").into());
    }
    tx.commit().await?;
    Ok(Json(TransportDetached { detached: true }))
}
