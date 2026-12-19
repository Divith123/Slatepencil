//! What the timetable returns, and the reads its routes share.

use api_contract::ApiError;
use domain_academic::timetable::teaching_days;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use super::week::place::ClassPlace;
use crate::{error::AppError, shared::workspace_now};

/// A member of staff, as a grid shows them.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct TimetablePerson {
    /// The membership.
    pub id: String,
    /// Their name.
    pub name: String,
    /// Their picture, if they have one.
    pub image: Option<String>,
}

/// A subject, as a lesson names it.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TimetableSubjectRef {
    /// The subject.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its short code, or empty.
    pub code: String,
}

/// A slot of the school day.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct TimetablePeriod {
    /// The slot (`preview-N` in a preview that was not saved).
    pub id: String,
    /// Its name.
    pub name: String,
    /// `HH:MM`.
    pub start_time: String,
    /// `HH:MM`.
    pub end_time: String,
    /// Whether it is a break.
    pub is_break: bool,
    /// How many timetable cells use this slot.
    pub lessons: i64,
}

/// A subject taught.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct TimetableSubject {
    /// The subject.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its short code, or empty.
    pub code: String,
    /// How many timetable cells teach this subject.
    pub lessons: i64,
}

/// One lesson in a section's week.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TimetableEntry {
    /// The lesson.
    pub id: String,
    /// `mon` … `sun`.
    pub day: String,
    /// The slot.
    pub period_id: String,
    /// What is taught.
    pub subject: TimetableSubjectRef,
    /// Who teaches it, if anyone is named.
    pub teacher: Option<TimetablePerson>,
    /// The room, or empty.
    pub room: String,
}

#[derive(FromRow)]
pub(super) struct EntryRow {
    id: String,
    day: String,
    period_id: String,
    subject_id: String,
    subject_name: String,
    subject_code: String,
    teacher_id: Option<String>,
    teacher_name: Option<String>,
    teacher_image: Option<String>,
    room: String,
}

impl From<EntryRow> for TimetableEntry {
    fn from(row: EntryRow) -> Self {
        Self {
            id: row.id,
            day: row.day,
            period_id: row.period_id,
            subject: TimetableSubjectRef {
                id: row.subject_id,
                name: row.subject_name,
                code: row.subject_code,
            },
            teacher: row.teacher_id.map(|id| TimetablePerson {
                id,
                name: row.teacher_name.unwrap_or_default(),
                image: row.teacher_image,
            }),
            room: row.room,
        }
    }
}

/// A lesson joined to its subject and its teacher; `where` and `order by` are appended.
pub(super) const ENTRY_SELECT: &str = "select e.id, e.day, e.period_id, s.id as subject_id, s.name as subject_name,
        s.code as subject_code, m.id as teacher_id, u.name as teacher_name, u.image as teacher_image, e.room
   from timetable_entry e
   join subject s on s.id = e.subject_id
   left join workspace_member m on m.id = e.teacher_id
   left join \"user\" u on u.id = m.user_id";

/// The one cell of a week (`$1` workspace, `$2` class, `$3` section or null, `$4` day, `$5` period).
pub(super) const CELL: &str =
    "e.workspace_id = $1 and e.class_id = $2 and e.section_id is not distinct from $3
        and e.day = $4 and e.period_id = $5";

pub(super) fn period_missing() -> AppError {
    ApiError::not_found("That {period} was not found.").into()
}

pub(super) fn subject_missing() -> AppError {
    ApiError::not_found("That {subject} was not found.").into()
}

pub(super) const PERIOD_COLUMNS: &str = "p.id, p.name, p.start_time, p.end_time, p.is_break,
        (select count(*) from timetable_entry e where e.period_id = p.id and e.workspace_id = p.workspace_id) as lessons";

pub(super) const SUBJECT_COLUMNS: &str = "s.id, s.name, s.code,
        (select count(*) from timetable_entry e where e.subject_id = s.id and e.workspace_id = s.workspace_id) as lessons";

/// The slots of the school day, earliest first.
pub(super) async fn periods(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<Vec<TimetablePeriod>, AppError> {
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {PERIOD_COLUMNS} from period p where p.workspace_id = $1 order by p.start_time, p.id"
    )))
    .bind(workspace)
    .fetch_all(conn)
    .await?)
}

/// The subjects taught, by name.
pub(super) async fn subjects(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<Vec<TimetableSubject>, AppError> {
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {SUBJECT_COLUMNS} from subject s where s.workspace_id = $1 order by lower(s.name), s.id"
    )))
    .bind(workspace)
    .fetch_all(conn)
    .await?)
}

/// One slot of this institution.
pub(super) async fn period(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<TimetablePeriod, AppError> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {PERIOD_COLUMNS} from period p where p.workspace_id = $1 and p.id = $2"
    )))
    .bind(workspace)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(period_missing)
}

/// One subject of this institution.
pub(super) async fn subject(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<TimetableSubject, AppError> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {SUBJECT_COLUMNS} from subject s where s.workspace_id = $1 and s.id = $2"
    )))
    .bind(workspace)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(subject_missing)
}

/// The slot a request names: 400 when it names none, 404 when it is not ours.
pub(super) async fn find_period(
    conn: &mut PgConnection,
    workspace: &str,
    id: Option<&str>,
) -> Result<TimetablePeriod, AppError> {
    let id = id
        .filter(|id| !id.is_empty())
        .ok_or_else(|| ApiError::invalid("Choose {a period}."))?;
    period(conn, workspace, id).await
}

/// The days lessons are held, and today's date where the institution is.
pub(super) async fn calendar(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<(Vec<&'static str>, String), AppError> {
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
    Ok((
        teaching_days(&named),
        workspace_now::today(conn, workspace).await?,
    ))
}

/// A weekday id, held to the days lessons are held.
pub(super) fn teaching_day(
    days: &[&'static str],
    day: Option<&str>,
) -> Result<&'static str, AppError> {
    let day = day
        .and_then(domain_academic::timetable::parse_day)
        .ok_or_else(|| ApiError::invalid("Choose a day."))?;
    if days.contains(&day) {
        Ok(day)
    } else {
        Err(ApiError::invalid("Lessons are not held on that day.").into())
    }
}

/// A member of staff of this institution (anyone but a parent), or a 404.
pub(super) async fn require_member(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<(), AppError> {
    let found: Option<String> = sqlx::query_scalar(
        "select id from workspace_member where id = $1 and workspace_id = $2 and role <> $3",
    )
    .bind(id)
    .bind(workspace)
    .bind(authz::roles::PORTAL_ROLE)
    .fetch_optional(conn)
    .await?;
    found
        .map(|_| ())
        .ok_or_else(|| ApiError::not_found("That {staff} was not found.").into())
}

/// Holds one period of one weekday until the transaction ends. Every change that could put two
/// lessons in one room, or one teacher in two places, at that time takes it: a lesson set in the
/// weekly timetable and cover arranged for a date on that weekday alike.
pub(super) async fn lock_period(
    conn: &mut PgConnection,
    workspace: &str,
    day: &str,
    period_id: &str,
) -> Result<(), AppError> {
    sqlx::query("select pg_advisory_xact_lock(hashtext($1))")
        .bind(format!("timetable:{workspace}:{day}:{period_id}"))
        .execute(conn)
        .await?;
    Ok(())
}

/// The lesson in one cell of a week, if there is one.
pub(super) async fn entry_in(
    conn: &mut PgConnection,
    workspace: &str,
    place: &ClassPlace,
    day: &str,
    period_id: &str,
) -> Result<Option<TimetableEntry>, AppError> {
    let row: Option<EntryRow> =
        sqlx::query_as(sqlx::AssertSqlSafe(format!("{ENTRY_SELECT} where {CELL}")))
            .bind(workspace)
            .bind(&place.class_id)
            .bind(&place.section_id)
            .bind(day)
            .bind(period_id)
            .fetch_optional(conn)
            .await?;
    Ok(row.map(TimetableEntry::from))
}
