//! The week each person keeps.

use std::collections::{HashMap, HashSet};

use api_contract::ApiError;
use axum::{Json, extract::State};
use persistence::tenant::TenantTx;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::payroll::{
    model::{PersonShifts, ShiftDay, StaffShifts},
    policy::{PayrollEdit, PayrollView},
    request::input,
    shared::{Person, currency},
};
use crate::{error::AppError, extract::access::Permitted, http::JsonBody, state::AppState};

/// The week each person who is still on the books keeps, rest days left out.
async fn read(conn: &mut PgConnection, workspace: &str) -> Result<StaffShifts, AppError> {
    let people: Vec<Person> = sqlx::query_as(
        "select id, first_name, last_name from staff_member
          where workspace_id = $1 and status <> 'left' order by first_name, last_name, id",
    )
    .bind(workspace)
    .fetch_all(&mut *conn)
    .await?;
    let rows: Vec<(String, ShiftDay)> = sqlx::query_as::<_, (String, i32, String, String)>(
        "select staff_id, weekday, start_time, end_time from staff_shift where workspace_id = $1 order by weekday, id",
    )
    .bind(workspace)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .map(|(staff, weekday, start, end)| (staff, ShiftDay { weekday, start, end }))
    .collect();
    let mut by_person: HashMap<String, Vec<ShiftDay>> = HashMap::new();
    for (staff, day) in rows {
        by_person.entry(staff).or_default().push(day);
    }
    let currency = currency(conn, workspace).await?;
    let shifts = people
        .iter()
        .map(|person| PersonShifts {
            staff_name: person.name(),
            days: by_person.remove(&person.id).unwrap_or_default(),
            staff_id: person.id.clone(),
        })
        .collect();
    Ok(StaffShifts { currency, shifts })
}

/// The week each person keeps.
#[utoipa::path(
    get,
    path = "/v1/payroll/shifts",
    tag = "payroll",
    responses(
        (status = 200, body = StaffShifts),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn list(
    State(state): State<AppState>,
    access: Permitted<PayrollView>,
) -> Result<Json<StaffShifts>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    Ok(Json(read(tx.conn(), &access.workspace_id).await?))
}

/// Replace one person's week.
#[utoipa::path(
    put,
    path = "/v1/payroll/shifts",
    tag = "payroll",
    request_body(content = Value, description = "staffId, days: [{ weekday 0 (Sunday) to 6, start, end: HH:MM }]"),
    responses(
        (status = 200, body = StaffShifts),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such person", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn save(
    State(state): State<AppState>,
    access: Permitted<PayrollEdit>,
    JsonBody(body): JsonBody,
) -> Result<Json<StaffShifts>, AppError> {
    let body = input::shifts_body(&body)?;
    let days = body.entries("days")?;
    let workspace = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    // Held while the week is replaced, so two saves for one person cannot interleave.
    let person: String = sqlx::query_scalar(
        "select id from staff_member where id = $1 and workspace_id = $2 for update",
    )
    .bind(body.text("staffId"))
    .bind(workspace)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ApiError::not_found("That person is not on the staff list."))?;
    let mut seen = HashSet::new();
    for day in &days {
        if !seen.insert(day.whole("weekday")) {
            return Err(ApiError::invalid("One day of the week cannot appear twice.").into());
        }
        if day.text("start") >= day.text("end") {
            return Err(ApiError::invalid("The day cannot end before it starts.").into());
        }
    }
    sqlx::query("delete from staff_shift where workspace_id = $1 and staff_id = $2")
        .bind(workspace)
        .bind(&person)
        .execute(&mut *conn)
        .await?;
    for day in &days {
        sqlx::query(
            "insert into staff_shift (id, workspace_id, staff_id, weekday, start_time, end_time)
             values ($1, $2, $3, $4, $5, $6)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(workspace)
        .bind(&person)
        .bind(i32::try_from(day.whole("weekday").unwrap_or_default()).unwrap_or_default())
        .bind(day.text("start"))
        .bind(day.text("end"))
        .execute(&mut *conn)
        .await?;
    }
    let saved = read(conn, workspace).await?;
    tx.commit().await?;
    Ok(Json(saved))
}
