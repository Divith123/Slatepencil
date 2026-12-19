//! The roll of one trip. Whoever is on the bus marks each rider boarded, off or absent; nothing
//! infers a safe arrival from anywhere else, and a rider who boarded stays "on board" until someone
//! marks them off.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_campus::transport::direction;
use domain_core::names::full_name;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::transport::{
    input,
    model::{ISO, route_missing},
    policy::{TransportEdit, TransportView},
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, Params, query_object, record_id},
    shared::workspace_now,
    state::AppState,
};

/// Where one rider is on one trip.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TransportRider {
    /// The student.
    pub student_id: String,
    /// Their name.
    pub student_name: String,
    /// Their admission number, or empty.
    pub admission_number: String,
    /// Their class, or empty.
    pub class_name: String,
    /// Their stop.
    pub stop_name: Option<String>,
    /// `boarded`, `alighted`, `absent`, or `waiting` when nobody has recorded them yet.
    pub state: String,
    /// When they boarded (ISO 8601, UTC).
    pub boarded_at: Option<String>,
    /// When they got off (ISO 8601, UTC).
    pub alighted_at: Option<String>,
}

/// The roll of one trip.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TransportRoster {
    /// The route.
    pub route_id: String,
    /// Its name.
    pub route_name: String,
    /// Today at the institution, `YYYY-MM-DD`.
    pub day: String,
    /// `pickup` or `drop`.
    pub direction: String,
    /// Everyone with a seat, by stop then name.
    pub riders: Vec<TransportRider>,
    /// Riders who boarded and have not been marked off: the ones to account for before the bus is
    /// done.
    pub on_board: i64,
    /// Riders nobody has recorded yet.
    pub waiting: i64,
}

#[derive(FromRow)]
struct RiderRow {
    student_id: String,
    first_name: String,
    last_name: String,
    admission_number: Option<String>,
    class_name: Option<String>,
    stop_name: Option<String>,
    state: Option<String>,
    boarded_at: Option<String>,
    alighted_at: Option<String>,
}

async fn route_name(
    conn: &mut PgConnection,
    workspace: &str,
    route: &str,
) -> Result<String, AppError> {
    sqlx::query_scalar("select name from transport_route where workspace_id = $1 and id = $2")
        .bind(workspace)
        .bind(route)
        .fetch_optional(conn)
        .await?
        .ok_or_else(route_missing)
}

async fn roster_of(
    conn: &mut PgConnection,
    workspace: &str,
    route: &str,
    way: &'static str,
) -> Result<TransportRoster, AppError> {
    let name = route_name(conn, workspace, route).await?;
    let day = workspace_now::today(conn, workspace).await?;
    let rows: Vec<RiderRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select s.id as student_id, s.first_name, s.last_name, s.admission_number, c.name as class_name,
                st.name as stop_name, b.status as state, to_char(b.boarded_at, {ISO}) as boarded_at,
                to_char(b.alighted_at, {ISO}) as alighted_at
           from transport_allocation a
           join student s on s.id = a.student_id
           left join transport_stop st on st.id = a.stop_id
           left join school_class c on c.id = s.class_id
           left join transport_boarding b on b.route_id = $2 and b.student_id = a.student_id
                and b.day = $3::date and b.direction = $4
          where a.workspace_id = $1 and a.route_id = $2
          order by st.position, s.first_name, s.last_name, s.id"
    )))
    .bind(workspace)
    .bind(route)
    .bind(&day)
    .bind(way)
    .fetch_all(conn)
    .await?;
    let riders: Vec<TransportRider> = rows
        .into_iter()
        .map(|one| TransportRider {
            student_name: full_name(&one.first_name, Some(&one.last_name)),
            admission_number: one.admission_number.unwrap_or_default(),
            class_name: one.class_name.unwrap_or_default(),
            state: one.state.unwrap_or_else(|| "waiting".to_owned()),
            student_id: one.student_id,
            stop_name: one.stop_name,
            boarded_at: one.boarded_at,
            alighted_at: one.alighted_at,
        })
        .collect();
    let count = |state: &str| {
        i64::try_from(riders.iter().filter(|r| r.state == state).count()).unwrap_or(i64::MAX)
    };
    Ok(TransportRoster {
        route_id: route.to_owned(),
        route_name: name,
        day,
        direction: way.to_owned(),
        on_board: count("boarded"),
        waiting: count("waiting"),
        riders,
    })
}

/// Today's roll for a route: who is waiting, on board, off or absent.
#[utoipa::path(
    get,
    path = "/v1/transport/routes/{id}/roster",
    tag = "transport",
    params(
        ("id" = String, Path, description = "The route"),
        ("direction" = Option<String>, Query, description = "`pickup` (the default) or `drop`"),
    ),
    responses(
        (status = 200, body = TransportRoster),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::transport) async fn roster(
    State(state): State<AppState>,
    access: Permitted<TransportView>,
    Path(id): Path<String>,
    params: Params,
) -> Result<Json<TransportRoster>, AppError> {
    record_id(&id)?;
    let query = input::roster_query(&query_object(&params))?;
    let way = direction(query.0.get("direction"));
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    Ok(Json(
        roster_of(tx.conn(), &access.workspace_id, &id, way).await?,
    ))
}

/// Mark a rider boarded, off or absent on today's trip. Boarded or absent first; off only after
/// boarded.
#[utoipa::path(
    post,
    path = "/v1/transport/routes/{id}/roster",
    tag = "transport",
    params(("id" = String, Path, description = "The route")),
    request_body(content = Value, description = "studentId, status (boarded, alighted or absent); direction? (pickup or drop)"),
    responses(
        (status = 200, body = TransportRoster),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "They have not boarded, so they cannot be marked off", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::transport) async fn mark(
    State(state): State<AppState>,
    access: Permitted<TransportEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<TransportRoster>, AppError> {
    record_id(&id)?;
    let kept = input::boarding_body(&body)?;
    let student = kept.text("studentId").unwrap_or_default();
    let status = kept.text("status").unwrap_or_default();
    let way = direction(kept.0.get("direction"));
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    route_name(conn, &access.workspace_id, &id).await?;
    let seated: bool = sqlx::query_scalar(
        "select exists (select 1 from transport_allocation where route_id = $1 and student_id = $2)",
    )
    .bind(&id)
    .bind(student)
    .fetch_one(&mut *conn)
    .await?;
    if !seated {
        return Err(ApiError::not_found("They do not have a seat on this route.").into());
    }
    let day = workspace_now::today(conn, &access.workspace_id).await?;
    let before: Option<String> = sqlx::query_scalar(
        "select status from transport_boarding
          where route_id = $1 and student_id = $2 and day = $3::date and direction = $4 for update",
    )
    .bind(&id)
    .bind(student)
    .bind(&day)
    .bind(way)
    .fetch_optional(&mut *conn)
    .await?;
    if status == "alighted" && !matches!(before.as_deref(), Some("boarded" | "alighted")) {
        return Err(ApiError::conflict(
            "not-boarded",
            "They have not boarded, so they cannot be marked off.",
        )
        .into());
    }
    // Two people marking the same rider first, at once: the later mark wins instead of failing.
    sqlx::query(
        "insert into transport_boarding (id, workspace_id, route_id, student_id, day, direction, status,
                boarded_at, alighted_at, recorded_by)
         values ($1, $2, $3, $4, $5::date, $6, $7,
                 case when $7 = 'boarded' then clock_timestamp() at time zone 'utc' end, null, $8)
         on conflict (route_id, student_id, day, direction) do update set
            status = excluded.status,
            boarded_at = case $7 when 'boarded' then excluded.boarded_at
                               when 'absent' then null
                               else transport_boarding.boarded_at end,
            alighted_at = case when $7 = 'alighted' then clock_timestamp() at time zone 'utc' end,
            recorded_by = excluded.recorded_by,
            updated_at = now() at time zone 'utc'",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&access.workspace_id)
    .bind(&id)
    .bind(student)
    .bind(&day)
    .bind(way)
    .bind(status)
    .bind(&access.member_id)
    .execute(&mut *conn)
    .await?;
    let roll = roster_of(conn, &access.workspace_id, &id, way).await?;
    tx.commit().await?;
    Ok(Json(roll))
}
