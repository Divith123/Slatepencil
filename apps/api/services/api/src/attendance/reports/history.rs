//! One student's marks over a period.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_academic::{
    attendance::{Counts, attendance_percent},
    timetable::parse_iso_date,
};
use domain_core::calendar::add_days;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::attendance::{
    input,
    model::{self, CHANGES_MAX, ISO},
    policy::AttendanceView,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Params, query_object, record_id},
    state::AppState,
};

const HISTORY_MAX: i64 = 200;

/// The student a history is about.
#[derive(Debug, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceHistoryStudent {
    /// The student.
    pub id: String,
    /// Given names.
    pub first_name: String,
    /// Family name.
    pub last_name: String,
    /// Admission number, if any.
    pub admission_number: Option<String>,
    /// Their class.
    pub class_name: Option<String>,
    /// Their section.
    pub section_name: Option<String>,
}

/// The totals of a stretch of days.
#[derive(Debug, Serialize, ToSchema)]
pub struct AttendanceHistoryCounts {
    /// Days present.
    pub present: i64,
    /// Days late.
    pub late: i64,
    /// Days absent.
    pub absent: i64,
    /// Days on leave.
    pub leave: i64,
    /// Days with any mark.
    pub marked: i64,
    /// The share of marked days they were there.
    pub percent: Option<i64>,
}

/// One marked day.
#[derive(Debug, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceHistoryRecord {
    /// The day.
    pub date: String,
    /// The mark.
    pub status: String,
    /// Its note.
    pub note: String,
    /// Who marked it.
    pub marked_by_name: String,
}

/// A change to a mark after it was first saved.
#[derive(Debug, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceHistoryChange {
    /// The day of the mark.
    pub date: String,
    /// What it was.
    pub prior_status: Option<String>,
    /// What it became.
    pub new_status: Option<String>,
    /// Why.
    pub reason: String,
    /// Who changed it.
    pub actor_name: String,
    /// When (UTC, ISO 8601).
    pub at: String,
}

/// One student's marks over a period, newest first, with the totals.
#[derive(Debug, Serialize, ToSchema)]
pub struct AttendanceHistory {
    /// The first day.
    pub from: String,
    /// The last day.
    pub to: String,
    /// The student.
    pub student: AttendanceHistoryStudent,
    /// The totals.
    pub counts: AttendanceHistoryCounts,
    /// The marked days, newest first, at most 200.
    pub records: Vec<AttendanceHistoryRecord>,
    /// The recorded changes, newest first, at most 50.
    pub changes: Vec<AttendanceHistoryChange>,
}

/// One student's marks over a period (the last 30 days when no dates are given).
#[utoipa::path(
    get,
    path = "/v1/attendance/students/{studentId}",
    tag = "attendance",
    params(
        ("studentId" = String, Path, description = "The student"),
        ("from" = Option<String>, Query, description = "First day"),
        ("to" = Option<String>, Query, description = "Last day (default: today)"),
    ),
    responses(
        (status = 200, body = AttendanceHistory),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::attendance) async fn history(
    State(state): State<AppState>,
    access: Permitted<AttendanceView>,
    Path(student_id): Path<String>,
    params: Params,
) -> Result<Json<AttendanceHistory>, AppError> {
    record_id(&student_id)?;
    let query = input::history_query(&query_object(&params))?;
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    let clock = model::clock(conn, ws).await?;
    let to = query
        .text("to")
        .and_then(parse_iso_date)
        .map_or_else(|| clock.today.clone(), str::to_owned);
    let from = match query.text("from").and_then(parse_iso_date) {
        Some(from) => from.to_owned(),
        None => add_days(&to, -29).ok_or_else(|| ApiError::invalid("Choose a real date."))?,
    };
    if from > to {
        return Err(ApiError::invalid("The last day comes before the first.").into());
    }
    let student: AttendanceHistoryStudent = sqlx::query_as(
        "select s.id, s.first_name, s.last_name, s.admission_number, c.name as class_name, sec.name as section_name
           from student s
           left join school_class c on c.id = s.class_id
           left join class_section sec on sec.id = s.section_id
          where s.workspace_id = $1 and s.id = $2",
    )
    .bind(ws)
    .bind(&student_id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ApiError::not_found("That {person} was not found."))?;
    let (counts, records, changes) = stretch(conn, ws, &student_id, (&from, &to)).await?;
    Ok(Json(AttendanceHistory {
        from,
        to,
        student,
        counts: AttendanceHistoryCounts {
            present: counts.present,
            late: counts.late,
            absent: counts.absent,
            leave: counts.leave,
            marked: counts.marked(),
            percent: attendance_percent(&counts),
        },
        records,
        changes,
    }))
}

/// A student's totals, marked days and recorded changes between two days.
async fn stretch(
    conn: &mut sqlx::PgConnection,
    workspace: &str,
    student: &str,
    (from, to): (&str, &str),
) -> Result<
    (
        Counts,
        Vec<AttendanceHistoryRecord>,
        Vec<AttendanceHistoryChange>,
    ),
    AppError,
> {
    let (present, late, absent, leave): (i64, i64, i64, i64) = sqlx::query_as(
        "select count(*) filter (where status = 'present'), count(*) filter (where status = 'late'),
                count(*) filter (where status = 'absent'), count(*) filter (where status = 'leave')
           from attendance_record
          where workspace_id = $1 and student_id = $2 and date >= $3::date and date <= $4::date",
    )
    .bind(workspace)
    .bind(student)
    .bind(from)
    .bind(to)
    .fetch_one(&mut *conn)
    .await?;
    let records = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select date::text as date, status, note, marked_by_name from attendance_record
          where workspace_id = $1 and student_id = $2 and date >= $3::date and date <= $4::date
          order by date desc limit {HISTORY_MAX}"
    )))
    .bind(workspace)
    .bind(student)
    .bind(from)
    .bind(to)
    .fetch_all(&mut *conn)
    .await?;
    let changes = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select date::text as date, prior_status, new_status, reason, actor_name, to_char(created_at, {ISO}) as at
           from attendance_correction
          where workspace_id = $1 and student_id = $2 and date >= $3::date and date <= $4::date
          order by created_at desc, id limit {CHANGES_MAX}"
    )))
    .bind(workspace)
    .bind(student)
    .bind(from)
    .bind(to)
    .fetch_all(conn)
    .await?;
    let counts = Counts {
        present,
        late,
        absent,
        leave,
    };
    Ok((counts, records, changes))
}
