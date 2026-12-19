//! An academic year as the API shows it, and how it is read from the database.

use serde::Serialize;
use sqlx::{FromRow, PgConnection, types::Json};
use utoipa::ToSchema;

use crate::error::AppError;
use api_contract::ApiError;

/// `YYYY-MM-DD"T"HH24:MI:SS.MS"Z"`, how the legacy printed a timestamp (`toISOString`).
pub(super) const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#;

/// The columns of a year, dates as text and moments as ISO strings.
pub(super) fn year_columns(a: &str) -> String {
    format!(
        "{a}.id, {a}.workspace_id, {a}.name, {a}.start_date::text as start_date, {a}.end_date::text as end_date,
         {a}.status, {a}.working_week, {a}.saturday_off,
         to_char({a}.closed_at, {ISO}) as closed_at, to_char({a}.reopened_at, {ISO}) as reopened_at,
         to_char({a}.created_at, {ISO}) as created_at, to_char({a}.updated_at, {ISO}) as updated_at,
         ({a}.closed_at is not null and {a}.reopened_at is null) as locked"
    )
}

/// A year as stored.
#[derive(Debug, FromRow)]
pub(super) struct YearRow {
    pub(super) id: String,
    pub(super) workspace_id: String,
    pub(super) name: String,
    pub(super) start_date: String,
    pub(super) end_date: String,
    pub(super) status: String,
    pub(super) working_week: Json<Vec<String>>,
    pub(super) saturday_off: String,
    pub(super) closed_at: Option<String>,
    pub(super) reopened_at: Option<String>,
    pub(super) created_at: String,
    pub(super) updated_at: String,
    /// Closed and not reopened: read-only.
    pub(super) locked: bool,
}

/// How many terms and calendar entries a year holds.
#[derive(Debug, Serialize, ToSchema, Default, Clone, Copy)]
pub struct Counts {
    /// Terms.
    pub periods: i64,
    /// Calendar entries.
    pub events: i64,
}

/// The term that is running.
#[derive(Debug, Serialize, ToSchema, Clone, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ActivePeriod {
    /// The term.
    pub id: String,
    /// Its name.
    pub name: String,
    /// First day.
    pub start_date: String,
    /// Last day.
    pub end_date: String,
}

/// An academic year.
#[derive(Debug, Serialize, ToSchema, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Year {
    /// The year.
    pub id: String,
    /// `2026` or `2026–27`.
    pub name: String,
    /// First day, `YYYY-MM-DD`.
    pub start_date: String,
    /// Last day, `YYYY-MM-DD`.
    pub end_date: String,
    /// `upcoming`, `current`, `completed` or `archived`.
    pub status: String,
    /// The days of the week the institution works: `mon` … `sun`.
    pub working_week: Vec<String>,
    /// Which Saturdays are holidays: `none`, `second`, `first-third` or `second-fourth`.
    pub saturday_off: String,
    /// When it was closed.
    pub closed_at: Option<String>,
    /// When it was opened again for corrections.
    pub reopened_at: Option<String>,
    /// When it was added.
    pub created_at: String,
    /// When it last changed.
    pub updated_at: String,
    /// What it holds.
    pub counts: Counts,
    /// The running term, if any.
    pub active_period: Option<ActivePeriod>,
}

impl YearRow {
    pub(super) fn into_year(self, counts: Counts, active_period: Option<ActivePeriod>) -> Year {
        Year {
            id: self.id,
            name: self.name,
            start_date: self.start_date,
            end_date: self.end_date,
            status: self.status,
            working_week: self.working_week.0,
            saturday_off: self.saturday_off,
            closed_at: self.closed_at,
            reopened_at: self.reopened_at,
            created_at: self.created_at,
            updated_at: self.updated_at,
            counts,
            active_period,
        }
    }
}

/// A term.
#[derive(Debug, Serialize, ToSchema, Clone, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Period {
    /// The term.
    pub id: String,
    /// Its year.
    pub academic_year_id: String,
    /// Its name.
    pub name: String,
    /// `term`, `semester`, `trimester` or `quarter`.
    #[serde(rename = "type")]
    pub kind: String,
    /// Its place among the year's terms, from 1.
    pub sequence: i32,
    /// First day.
    pub start_date: String,
    /// Last day.
    pub end_date: String,
    /// `upcoming`, `active` or `completed`.
    pub status: String,
}

pub(super) const PERIOD_COLUMNS: &str = "id, academic_year_id, name, type as kind, sequence, start_date::text as start_date, end_date::text as end_date, status";

/// A holiday, exam week or other entry on the calendar.
#[derive(Debug, Serialize, ToSchema, Clone, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct CalendarEvent {
    /// The entry.
    pub id: String,
    /// Its year.
    pub academic_year_id: String,
    /// What it is called.
    pub title: String,
    /// The kind of entry.
    pub event_type: String,
    /// First day.
    pub start_date: String,
    /// Last day.
    pub end_date: String,
    /// `HH:MM` when it has a time.
    pub start_time: Option<String>,
    /// `HH:MM` when it has a time.
    pub end_time: Option<String>,
    /// Where.
    pub location: String,
    /// `everyone` or `staff`.
    pub audience: String,
    /// More about it.
    pub description: String,
}

/// One line of a year's history.
#[derive(Debug, Serialize, ToSchema, Clone, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct YearEvent {
    /// The entry.
    pub id: String,
    /// `created`, `made_current`, `closed`, `reopened`, `archived` or `restored`.
    pub action: String,
    /// Why, when a reason was given.
    pub reason: String,
    /// Who did it.
    pub actor_name: String,
    /// When.
    pub created_at: String,
}

/// A year with its terms, calendar and recent history.
#[derive(Debug, Serialize, ToSchema)]
pub struct YearDetail {
    /// The year.
    #[serde(flatten)]
    pub year: Year,
    /// Its terms, in order.
    pub periods: Vec<Period>,
    /// Its calendar, by start day.
    pub events: Vec<CalendarEvent>,
    /// The latest twenty things done to it, newest first.
    pub activity: Vec<YearEvent>,
}

const NOT_FOUND: &str = "That {academicYear} was not found.";

/// A year of this institution.
pub(super) async fn year_of(
    conn: &mut PgConnection,
    workspace_id: &str,
    id: &str,
    lock: bool,
) -> Result<YearRow, AppError> {
    let sql = format!(
        "select {} from academic_year y where y.id = $1 and y.workspace_id = $2{}",
        year_columns("y"),
        if lock { " for update" } else { "" }
    );
    let row: Option<YearRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(workspace_id)
        .fetch_optional(conn)
        .await?;
    row.ok_or_else(|| ApiError::not_found(NOT_FOUND).into())
}

/// Everything the detail screen shows for a year.
pub(super) async fn detail_for(
    conn: &mut PgConnection,
    year: YearRow,
) -> Result<YearDetail, AppError> {
    let periods: Vec<Period> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {PERIOD_COLUMNS} from academic_period where academic_year_id = $1 order by sequence"
    )))
    .bind(&year.id)
    .fetch_all(&mut *conn)
    .await?;
    let events: Vec<CalendarEvent> = sqlx::query_as(
        "select id, academic_year_id, title, event_type, start_date::text as start_date, end_date::text as end_date,
                start_time, end_time, location, audience, description
           from academic_calendar_event where academic_year_id = $1 order by start_date, id",
    )
    .bind(&year.id)
    .fetch_all(&mut *conn)
    .await?;
    let activity: Vec<YearEvent> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select id, action, reason, actor_name, to_char(created_at, {ISO}) as created_at
           from academic_year_event where academic_year_id = $1 order by created_at desc, id limit 20"
    )))
    .bind(&year.id)
    .fetch_all(&mut *conn)
    .await?;

    let active = periods
        .iter()
        .find(|p| p.status == "active")
        .map(|p| ActivePeriod {
            id: p.id.clone(),
            name: p.name.clone(),
            start_date: p.start_date.clone(),
            end_date: p.end_date.clone(),
        });
    let counts = Counts {
        periods: i64::try_from(periods.len()).unwrap_or(i64::MAX),
        events: i64::try_from(events.len()).unwrap_or(i64::MAX),
    };
    Ok(YearDetail {
        year: year.into_year(counts, active),
        periods,
        events,
        activity,
    })
}

/// Writes that a year was moved through its life, in the caller's transaction.
pub(super) async fn record(
    conn: &mut PgConnection,
    year: &YearRow,
    action: &str,
    reason: &str,
    actor: &crate::extract::access::SessionUser,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into academic_year_event (id, academic_year_id, workspace_id, action, reason, actor_id, actor_name, created_at)
         values ($1, $2, $3, $4, $5, $6, $7, now() at time zone 'utc')",
    )
    .bind(uuid::Uuid::new_v4().to_string())
    .bind(&year.id)
    .bind(&year.workspace_id)
    .bind(action)
    .bind(reason)
    .bind(&actor.id)
    .bind(&actor.name)
    .execute(conn)
    .await?;
    Ok(())
}
