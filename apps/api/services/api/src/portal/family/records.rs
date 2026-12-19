//! One child's attendance and week of lessons, as the family sees them.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_academic::{attendance::attendance_percent, timetable::teaching_days};
use domain_institution::portal::{month_bounds, parse_month};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::portal::{
    account::me::counts_between,
    input,
    model::{PortalChild, own},
};
use crate::{
    error::AppError,
    extract::kinds::Parent,
    http::{Params, record_id},
    shared::workspace_now,
    state::AppState,
};

/// The most days of marks one month holds.
const DAYS_MAX: i64 = 200;

/// The totals of a month.
#[derive(Debug, Serialize, ToSchema)]
pub struct PortalAttendanceCounts {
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
pub struct PortalAttendanceDay {
    /// The day.
    pub date: String,
    /// `present`, `late`, `absent` or `leave`.
    pub status: String,
    /// The note on it.
    pub note: String,
}

/// A month of a child's attendance.
#[derive(Debug, Serialize, ToSchema)]
pub struct PortalAttendanceMonth {
    /// The child.
    pub child: PortalChild,
    /// `YYYY-MM`.
    pub month: String,
    /// Today at the school.
    pub today: String,
    /// The totals.
    pub counts: PortalAttendanceCounts,
    /// The marked days, oldest first.
    pub days: Vec<PortalAttendanceDay>,
}

/// A slot of the school day.
#[derive(Debug, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct PortalPeriod {
    /// The slot.
    pub id: String,
    /// Its name.
    pub name: String,
    /// `HH:MM`.
    pub start_time: String,
    /// `HH:MM`.
    pub end_time: String,
    /// Whether it is a break.
    pub is_break: bool,
}

/// One lesson in the child's week.
#[derive(Debug, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct PortalLesson {
    /// `mon` … `sun`.
    pub day: String,
    /// The slot.
    pub period_id: String,
    /// What is taught.
    pub subject: String,
    /// Who teaches it, if anyone is named.
    pub teacher: Option<String>,
    /// The room, or empty.
    pub room: String,
}

/// A child's week of lessons.
#[derive(Debug, Serialize, ToSchema)]
pub struct PortalTimetable {
    /// The child.
    pub child: PortalChild,
    /// False while the child has not been put in a class, so there is no week to show.
    pub placed: bool,
    /// The weekday ids lessons are held on.
    pub days: Vec<&'static str>,
    /// The slots of the school day.
    pub periods: Vec<PortalPeriod>,
    /// The lessons.
    pub lessons: Vec<PortalLesson>,
}

/// A month of a child's attendance; this month when none is named.
#[utoipa::path(
    get,
    path = "/v1/portal/children/{id}/attendance",
    tag = "portal",
    params(
        ("id" = String, Path, description = "The child"),
        ("month" = Option<String>, Query, description = "YYYY-MM, this month when omitted"),
    ),
    responses(
        (status = 200, body = PortalAttendanceMonth),
        (status = 400, description = "Not a month", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "Not one of the parent's children", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::portal) async fn attendance(
    State(state): State<AppState>,
    parent: Parent,
    Path(id): Path<String>,
    params: Params,
) -> Result<Json<PortalAttendanceMonth>, AppError> {
    record_id(&id)?;
    input::month_query(&params)?;
    let child = own(&parent, &id)?;
    let workspace = parent.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, workspace).await?;
    let month = match params.get("month").filter(|m| !m.is_empty()) {
        None => today.get(..7).unwrap_or_default(),
        Some(text) => parse_month(text).ok_or_else(|| ApiError::invalid("Choose a month."))?,
    };
    let (from, to) = month_bounds(month).ok_or_else(|| ApiError::invalid("Choose a month."))?;
    let counts = counts_between(conn, workspace, &id, (&from, &to)).await?;
    let days: Vec<PortalAttendanceDay> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select date::text as date, status, note from (
             select date, status, note from attendance_record
              where workspace_id = $1 and student_id = $2 and date >= $3::date and date <= $4::date
              order by date desc limit {DAYS_MAX}) m
          order by date"
    )))
    .bind(workspace)
    .bind(&id)
    .bind(&from)
    .bind(&to)
    .fetch_all(conn)
    .await?;
    Ok(Json(PortalAttendanceMonth {
        child,
        month: month.to_owned(),
        today,
        counts: PortalAttendanceCounts {
            present: counts.present,
            late: counts.late,
            absent: counts.absent,
            leave: counts.leave,
            marked: counts.marked(),
            percent: attendance_percent(&counts),
        },
        days,
    }))
}

/// A child's week of lessons.
#[utoipa::path(
    get,
    path = "/v1/portal/children/{id}/timetable",
    tag = "portal",
    params(("id" = String, Path, description = "The child")),
    responses(
        (status = 200, body = PortalTimetable),
        (status = 404, description = "Not one of the parent's children", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::portal) async fn timetable(
    State(state): State<AppState>,
    parent: Parent,
    Path(id): Path<String>,
) -> Result<Json<PortalTimetable>, AppError> {
    record_id(&id)?;
    let child = own(&parent, &id)?;
    let (class, section) = parent
        .own_child(&id)
        .map(|c| (c.class_id.clone(), c.section_id.clone()))?;
    let workspace = parent.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let week: Option<sqlx::types::Json<Vec<serde_json::Value>>> =
        sqlx::query_scalar("select working_week from workspace where id = $1")
            .bind(workspace)
            .fetch_optional(&mut *conn)
            .await?;
    let week: Vec<String> = week
        .map_or_default(|json| json.0)
        .into_iter()
        .filter_map(|day| day.as_str().map(str::to_owned))
        .collect();
    let named: Vec<&str> = week.iter().map(String::as_str).collect();
    let days = teaching_days(&named);
    let periods: Vec<PortalPeriod> = sqlx::query_as(
        "select id, name, start_time, end_time, is_break from period
          where workspace_id = $1 order by start_time, id",
    )
    .bind(workspace)
    .fetch_all(&mut *conn)
    .await?;
    let Some(class) = class else {
        return Ok(Json(PortalTimetable {
            child,
            placed: false,
            days,
            periods,
            lessons: Vec::new(),
        }));
    };
    // A child's week is the one their class keeps, in the section they are in if they are in one.
    let lessons: Vec<PortalLesson> = sqlx::query_as(
        r#"select e.day, e.period_id, s.name as subject, nullif(u.name, '') as teacher, e.room
             from timetable_entry e
             join subject s on s.id = e.subject_id
             left join workspace_member m on m.id = e.teacher_id
             left join "user" u on u.id = m.user_id
            where e.workspace_id = $1 and e.class_id = $2 and e.section_id is not distinct from $3
            order by e.created_at, e.id"#,
    )
    .bind(workspace)
    .bind(&class)
    .bind(section.as_deref())
    .fetch_all(conn)
    .await?;
    Ok(Json(PortalTimetable {
        child,
        placed: true,
        days,
        periods,
        lessons,
    }))
}
