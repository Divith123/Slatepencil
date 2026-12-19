//! The school's own calendar entries: the one writer of `academic_calendar_event`.
//!
//! An entry belongs to the academic year its dates fall in, and a closed year's entries stay as
//! they were. The same handlers serve the entry routes of the calendar and the ones addressed
//! through a year, as the year settings use them.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_academic::calendar::{EntryFields, EntryInput, settle_entry};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;
use uuid::Uuid;

use super::input;
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{Done, JsonBody, record_id},
    shared::policies::{CalendarDelete, CalendarEdit, CalendarView},
    state::AppState,
};

/// A school entry as the API returns it.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct CalendarEntry {
    /// The entry.
    pub id: String,
    /// The academic year it belongs to.
    pub academic_year_id: String,
    /// `holiday`, `exam`, `event`, `vacation`, `meeting` or `closure`.
    #[serde(rename = "type")]
    pub kind: String,
    /// What it is called.
    pub title: String,
    /// First day.
    pub start_date: String,
    /// Last day.
    pub end_date: String,
    /// `HH:MM`, or null for all day.
    pub start_time: Option<String>,
    /// `HH:MM`, or null for all day.
    pub end_time: Option<String>,
    /// Where.
    pub location: String,
    /// `everyone` or `staff`.
    pub audience: String,
    /// More about it.
    pub description: String,
    /// Who added it.
    pub created_by_name: String,
}

/// One entry.
#[derive(Debug, Serialize, ToSchema)]
pub struct EntryEnvelope {
    /// The entry.
    pub entry: CalendarEntry,
}

/// One entry, in the form the year settings read.
#[derive(Debug, Serialize, ToSchema)]
pub struct EventEnvelope {
    /// The entry.
    pub event: CalendarEntry,
}

const COLUMNS: &str = "e.id, e.academic_year_id, e.event_type as kind, e.title, e.start_date::text as start_date, e.end_date::text as end_date,
    e.start_time, e.end_time, e.location, e.audience, e.description, e.created_by_name";

#[derive(FromRow)]
struct Year {
    id: String,
    name: String,
    start_date: String,
    end_date: String,
    locked: bool,
}

const YEAR_COLUMNS: &str = "y.id, y.name, y.start_date::text as start_date, y.end_date::text as end_date, (y.closed_at is not null and y.reopened_at is null) as locked";

fn closed() -> AppError {
    ApiError::conflict(
        "year-closed",
        "This {academicYear} is closed. Reopen it to make changes.",
    )
    .into()
}

impl From<&CalendarEntry> for EntryFields {
    fn from(e: &CalendarEntry) -> Self {
        Self {
            title: e.title.clone(),
            kind: e.kind.clone(),
            start_date: e.start_date.clone(),
            end_date: e.end_date.clone(),
            start_time: e.start_time.clone(),
            end_time: e.end_time.clone(),
            location: e.location.clone(),
            audience: e.audience.clone(),
            description: e.description.clone(),
        }
    }
}

/// An entry of this institution, and its year; with `year_id`, only one in that year.
async fn find(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
    year_id: Option<&str>,
) -> Result<(CalendarEntry, Year), AppError> {
    let entry: Option<CalendarEntry> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from academic_calendar_event e join academic_year y on y.id = e.academic_year_id
          where e.id = $1 and y.workspace_id = $2 and ($3::text is null or y.id = $3) for update of e"
    )))
    .bind(id)
    .bind(workspace)
    .bind(year_id)
    .fetch_optional(&mut *conn)
    .await?;
    let entry = entry.ok_or_else(|| ApiError::not_found("That calendar entry was not found."))?;
    let year = year_row(conn, &entry.academic_year_id).await?;
    Ok((entry, year))
}

async fn year_row(conn: &mut PgConnection, id: &str) -> Result<Year, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {YEAR_COLUMNS} from academic_year y where y.id = $1"
    )))
    .bind(id)
    .fetch_one(conn)
    .await
}

/// The year whose dates hold a day; the earliest-starting one if two overlap.
async fn year_holding(
    conn: &mut PgConnection,
    workspace: &str,
    day: &str,
) -> Result<Year, AppError> {
    let year: Option<Year> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {YEAR_COLUMNS} from academic_year y where y.workspace_id = $1 and y.start_date <= $2::date and $2::date <= y.end_date
          order by y.start_date, y.id limit 1"
    )))
    .bind(workspace)
    .bind(day)
    .fetch_optional(conn)
    .await?;
    year.ok_or_else(|| {
        ApiError::invalid("No {academicYear} covers that day. Add the year in Settings first.")
            .into()
    })
}

fn assert_fits(year: &Year, fields: &EntryFields) -> Result<(), AppError> {
    if year.locked {
        return Err(closed());
    }
    if fields.start_date < year.start_date || fields.end_date > year.end_date {
        return Err(ApiError::invalid(format!(
            "It must fall within {} ({} to {}).",
            domain_core::text::escape_braces(&year.name),
            year.start_date,
            year.end_date
        ))
        .into());
    }
    Ok(())
}

pub(super) async fn add(
    state: &AppState,
    access: &Access,
    wanted: &EntryInput,
    year_id: Option<&str>,
) -> Result<CalendarEntry, AppError> {
    let fields = settle_entry(None, wanted).map_err(ApiError::invalid)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let year = match year_id {
        Some(id) => sqlx::query_as::<_, Year>(sqlx::AssertSqlSafe(format!(
            "select {YEAR_COLUMNS} from academic_year y where y.id = $1 and y.workspace_id = $2"
        )))
        .bind(id)
        .bind(&access.workspace_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| ApiError::not_found("That {academicYear} was not found."))?,
        None => year_holding(conn, &access.workspace_id, &fields.start_date).await?,
    };
    assert_fits(&year, &fields)?;
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into academic_calendar_event (id, academic_year_id, title, event_type, start_date, end_date, start_time, end_time, location, audience, description, created_by_name, created_at, updated_at)
         values ($1, $2, $3, $4, $5::date, $6::date, $7, $8, $9, $10, $11, $12, now() at time zone 'utc', now() at time zone 'utc')",
    )
    .bind(&id)
    .bind(&year.id)
    .bind(&fields.title)
    .bind(&fields.kind)
    .bind(&fields.start_date)
    .bind(&fields.end_date)
    .bind(&fields.start_time)
    .bind(&fields.end_time)
    .bind(&fields.location)
    .bind(&fields.audience)
    .bind(&fields.description)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await?;
    let entry = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from academic_calendar_event e where e.id = $1"
    )))
    .bind(&id)
    .fetch_one(&mut *conn)
    .await?;
    tx.commit().await?;
    Ok(entry)
}

pub(super) async fn change(
    state: &AppState,
    access: &Access,
    id: &str,
    wanted: &EntryInput,
    year_id: Option<&str>,
) -> Result<CalendarEntry, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let (entry, year) = find(conn, &access.workspace_id, id, year_id).await?;
    let fields =
        settle_entry(Some(&EntryFields::from(&entry)), wanted).map_err(ApiError::invalid)?;
    assert_fits(&year, &fields)?;
    sqlx::query(
        "update academic_calendar_event set title = $2, event_type = $3, start_date = $4::date, end_date = $5::date, start_time = $6,
                end_time = $7, location = $8, audience = $9, description = $10, updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(id)
    .bind(&fields.title)
    .bind(&fields.kind)
    .bind(&fields.start_date)
    .bind(&fields.end_date)
    .bind(&fields.start_time)
    .bind(&fields.end_time)
    .bind(&fields.location)
    .bind(&fields.audience)
    .bind(&fields.description)
    .execute(&mut *conn)
    .await?;
    let entry = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from academic_calendar_event e where e.id = $1"
    )))
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    tx.commit().await?;
    Ok(entry)
}

pub(super) async fn drop_entry(
    state: &AppState,
    access: &Access,
    id: &str,
    year_id: Option<&str>,
) -> Result<(), AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let (_, year) = find(conn, &access.workspace_id, id, year_id).await?;
    if year.locked {
        return Err(closed());
    }
    sqlx::query("delete from academic_calendar_event where id = $1")
        .bind(id)
        .execute(&mut *conn)
        .await?;
    tx.commit().await?;
    Ok(())
}

/// Add a holiday, event or meeting to the school calendar.
#[utoipa::path(
    post,
    path = "/v1/calendar/entries",
    tag = "calendar",
    request_body(content = Value, description = "title, startDate; endDate?, type?, startTime?, endTime?, location?, audience?, description?"),
    responses(
        (status = 201, body = EntryEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The year is closed", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn create(
    State(state): State<AppState>,
    access: Permitted<CalendarEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<EntryEnvelope>), AppError> {
    let wanted = input::entry(&body, false)?;
    Ok((
        StatusCode::CREATED,
        Json(EntryEnvelope {
            entry: add(&state, &access, &wanted, None).await?,
        }),
    ))
}

/// One school calendar entry.
#[utoipa::path(
    get,
    path = "/v1/calendar/entries/{id}",
    tag = "calendar",
    params(("id" = String, Path, description = "The entry")),
    responses(
        (status = 200, body = EntryEnvelope),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn one(
    State(state): State<AppState>,
    access: Permitted<CalendarView>,
    Path(id): Path<String>,
) -> Result<Json<EntryEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let (entry, _) = find(tx.conn(), &access.workspace_id, &id, None).await?;
    Ok(Json(EntryEnvelope { entry }))
}

/// Change a school calendar entry.
#[utoipa::path(
    patch,
    path = "/v1/calendar/entries/{id}",
    tag = "calendar",
    params(("id" = String, Path, description = "The entry")),
    request_body(content = Value, description = "Any field of an entry"),
    responses(
        (status = 200, body = EntryEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn update(
    State(state): State<AppState>,
    access: Permitted<CalendarEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<EntryEnvelope>, AppError> {
    record_id(&id)?;
    let wanted = input::entry(&body, false)?;
    Ok(Json(EntryEnvelope {
        entry: change(&state, &access, &id, &wanted, None).await?,
    }))
}

/// Remove a school calendar entry.
#[utoipa::path(
    delete,
    path = "/v1/calendar/entries/{id}",
    tag = "calendar",
    params(("id" = String, Path, description = "The entry")),
    responses(
        (status = 200, body = Done),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn remove(
    State(state): State<AppState>,
    access: Permitted<CalendarDelete>,
    Path(id): Path<String>,
) -> Result<Json<Done>, AppError> {
    record_id(&id)?;
    drop_entry(&state, &access, &id, None).await?;
    Ok(Json(Done::ok()))
}
