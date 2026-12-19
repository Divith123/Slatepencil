//! How everyone's day went, with the shift each was expected to keep.

use std::collections::{HashMap, HashSet};

use api_contract::ApiError;
use axum::{Json, extract::State};
use domain_core::{calendar::weekday_of, text::clean_text};
use persistence::tenant::TenantTx;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::payroll::{
    model::{Shift, StaffDayMark, StaffTime},
    policy::{PayrollEdit, PayrollView},
    request::input,
    shared::{Person, currency, real_day},
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, Params, query_object},
    shared::workspace_now,
    state::AppState,
};

#[derive(FromRow)]
struct Marked {
    staff_id: String,
    state: String,
    note: String,
    by_name: String,
}

#[derive(FromRow)]
struct Kept {
    staff_id: String,
    start_time: String,
    end_time: String,
}

/// One day of staff time, read for everyone who works here.
async fn read(
    conn: &mut PgConnection,
    workspace: &str,
    date: &str,
    today: String,
) -> Result<StaffTime, AppError> {
    real_day(date)?;
    let weekday = weekday_of(date)
        .and_then(|d| i32::try_from(d).ok())
        .unwrap_or_default();
    let people: Vec<Person> = sqlx::query_as(
        "select id, first_name, last_name from staff_member
          where workspace_id = $1 and status = 'active' order by first_name, last_name, id",
    )
    .bind(workspace)
    .fetch_all(&mut *conn)
    .await?;
    let marks: HashMap<String, Marked> = sqlx::query_as::<_, Marked>(
        "select staff_id, state, note, marked_by_name as by_name from staff_day where workspace_id = $1 and date = $2::date",
    )
    .bind(workspace)
    .bind(date)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .map(|m| (m.staff_id.clone(), m))
    .collect();
    let shifts: HashMap<String, Kept> = sqlx::query_as::<_, Kept>(
        "select staff_id, start_time, end_time from staff_shift where workspace_id = $1 and weekday = $2",
    )
    .bind(workspace)
    .bind(weekday)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .map(|s| (s.staff_id.clone(), s))
    .collect();
    let away: HashSet<String> = sqlx::query_scalar(
        "select staff_id from leave_request
          where workspace_id = $1 and status = 'approved' and from_date <= $2::date and to_date >= $2::date",
    )
    .bind(workspace)
    .bind(date)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .collect();
    let currency = currency(conn, workspace).await?;
    let marks = people
        .iter()
        .map(|person| {
            let mark = marks.get(&person.id);
            StaffDayMark {
                staff_name: person.name(),
                shift: shifts.get(&person.id).map(|s| Shift {
                    start: s.start_time.clone(),
                    end: s.end_time.clone(),
                }),
                state: mark.map(|m| m.state.clone()),
                on_leave: away.contains(&person.id),
                note: mark.map_or_default(|m| m.note.clone()),
                marked_by_name: mark.map_or_default(|m| m.by_name.clone()),
                staff_id: person.id.clone(),
            }
        })
        .collect();
    Ok(StaffTime {
        date: date.to_owned(),
        today,
        currency,
        marks,
    })
}

/// How everyone's day went, with the shift each was expected to keep.
#[utoipa::path(
    get,
    path = "/v1/payroll/time",
    tag = "payroll",
    params(("date" = Option<String>, Query, description = "YYYY-MM-DD, default today at the institution")),
    responses(
        (status = 200, body = StaffTime),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn view(
    State(state): State<AppState>,
    access: Permitted<PayrollView>,
    params: Params,
) -> Result<Json<StaffTime>, AppError> {
    let query = input::date_query(&query_object(&params))?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let date = query.opt_text("date").unwrap_or(&today).to_owned();
    Ok(Json(read(conn, &access.workspace_id, &date, today).await?))
}

/// Save a day of staff time.
#[utoipa::path(
    put,
    path = "/v1/payroll/time",
    tag = "payroll",
    request_body(content = Value, description = "date, marks: [{ staffId, state: present or absent, note? }]"),
    responses(
        (status = 200, body = StaffTime),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "An approved leave covers that day", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn save(
    State(state): State<AppState>,
    access: Permitted<PayrollEdit>,
    JsonBody(body): JsonBody,
) -> Result<Json<StaffTime>, AppError> {
    let body = input::time_body(&body)?;
    let marks = body.entries("marks")?;
    let date = body.text("date");
    let workspace = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, workspace).await?;
    real_day(date)?;
    if date > today.as_str() {
        return Err(ApiError::invalid("Staff time cannot be marked for a future date.").into());
    }
    let mut seen = HashSet::new();
    for mark in &marks {
        if !seen.insert(mark.text("staffId")) {
            return Err(
                ApiError::invalid("One person cannot carry two marks for the same day.").into(),
            );
        }
    }
    let ids: Vec<String> = seen.into_iter().map(str::to_owned).collect();
    let known: i64 = sqlx::query_scalar(
        "select count(*) from staff_member where workspace_id = $1 and id = any($2)",
    )
    .bind(workspace)
    .bind(&ids)
    .fetch_one(&mut *conn)
    .await?;
    if usize::try_from(known).ok() != Some(ids.len()) {
        return Err(ApiError::invalid("One of those people is not on the staff list.").into());
    }
    let covered: bool = sqlx::query_scalar(
        "select exists (select 1 from leave_request
          where workspace_id = $1 and status = 'approved' and from_date <= $2::date and to_date >= $2::date
            and staff_id = any($3))",
    )
    .bind(workspace)
    .bind(date)
    .bind(&ids)
    .fetch_one(&mut *conn)
    .await?;
    if covered {
        return Err(ApiError::conflict(
            "leave-covers-day",
            "An approved leave already covers that day, so there is no mark to save.",
        )
        .into());
    }
    for mark in &marks {
        sqlx::query(
            "insert into staff_day (id, workspace_id, staff_id, date, state, note, marked_by_id, marked_by_name)
             values ($1, $2, $3, $4::date, $5, $6, $7, $8)
             on conflict (staff_id, date) do update
                set state = excluded.state, note = excluded.note, marked_by_id = excluded.marked_by_id,
                    marked_by_name = excluded.marked_by_name",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(workspace)
        .bind(mark.text("staffId"))
        .bind(date)
        .bind(mark.text("state"))
        .bind(clean_text(mark.text("note"), 200))
        .bind(&access.member_id)
        .bind(&access.user.name)
        .execute(&mut *conn)
        .await?;
    }
    let saved = read(conn, workspace, date, today).await?;
    tx.commit().await?;
    Ok(Json(saved))
}
