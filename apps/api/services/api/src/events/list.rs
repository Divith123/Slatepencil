//! Reading events: the list, one event, and the people registered for one.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_core::calendar::is_day;
use domain_core::text::{cut_utf16, is_js_space};
use persistence::tenant::TenantTx;
use sqlx::PgConnection;

use super::{
    EventsView, GONE,
    model::{
        COLUMNS, EventRegistration, EventRegistrationList, EventRegistrationRow, FROM,
        REGISTRATION_COLUMNS, REGISTRATION_FROM, Row, SchoolEvent, SchoolEventEnvelope,
        SchoolEventList, may_edit,
    },
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{Page, PageBounds, Params, like_pattern, record_id},
    shared::workspace_now,
    state::AppState,
};

const PHASES: [&str; 5] = ["draft", "upcoming", "underway", "ended", "cancelled"];
const SEARCH_MAX: usize = 80;

const FILTER: &str = "e.workspace_id = $1 and ($2 or e.status <> 'draft')
    and ($4::text is null or e.title ilike $4 or e.venue ilike $4)
    and (case $5::text
           when 'draft' then e.status = 'draft'
           when 'cancelled' then e.status = 'cancelled'
           when 'upcoming' then e.status = 'published' and e.starts_on > $3::date
           when 'underway' then e.status = 'published' and e.starts_on <= $3::date and e.ends_on >= $3::date
           when 'ended' then e.status = 'published' and e.ends_on < $3::date
           else true end)
    and ($6::text is null or e.kind = $6)
    and ($7::text is null or e.audience = $7)
    and ($8::date is null or e.ends_on >= $8::date)
    and ($9::date is null or e.starts_on <= $9::date)
    and ($10::text is null or e.club_id = $10)";

fn choice<'a>(
    params: &'a Params,
    name: &str,
    allowed: &[&str],
) -> Result<Option<&'a str>, ApiError> {
    match params.get(name).map(str::trim).filter(|v| !v.is_empty()) {
        None => Ok(None),
        Some(v) if allowed.contains(&v) => Ok(Some(v)),
        Some(_) => Err(ApiError::invalid(format!("Choose a valid {name}."))),
    }
}

fn day<'a>(params: &'a Params, name: &str) -> Result<Option<&'a str>, ApiError> {
    match params.get(name).map(str::trim).filter(|v| !v.is_empty()) {
        None => Ok(None),
        Some(v) if is_day(v) => Ok(Some(v)),
        Some(_) => Err(ApiError::invalid(format!(
            "Give {name} as a day, like 2026-12-05."
        ))),
    }
}

/// Events, searched, filtered and paged. Drafts are listed only for those who may change events.
#[utoipa::path(
    get,
    path = "/v1/events",
    tag = "events",
    params(
        ("q" = Option<String>, Query, description = "Part of a title or venue (at most 80 characters)"),
        ("phase" = Option<String>, Query, description = "draft, upcoming, underway, ended or cancelled"),
        ("kind" = Option<String>, Query, description = "event or competition"),
        ("audience" = Option<String>, Query, description = "everyone, students or staff"),
        ("from" = Option<String>, Query, description = "Only events that run on or after this day"),
        ("to" = Option<String>, Query, description = "Only events that start on or before this day"),
        ("clubId" = Option<String>, Query, description = "Only the events of this club"),
        ("sort" = Option<String>, Query, description = "latest, otherwise soonest first"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = SchoolEventList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn list(
    State(state): State<AppState>,
    access: Permitted<EventsView>,
    params: Params,
) -> Result<Json<SchoolEventList>, AppError> {
    let phase = choice(&params, "phase", &PHASES)?;
    let kind = choice(&params, "kind", &domain_institution::events::KINDS)?;
    let audience = choice(&params, "audience", &domain_institution::events::AUDIENCES)?;
    let from = day(&params, "from")?;
    let to = day(&params, "to")?;
    let club = match params
        .get("clubId")
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        None => None,
        Some(id) => Some(record_id(id)?),
    };
    let words = cut_utf16(
        params
            .get("q")
            .unwrap_or_default()
            .trim_matches(is_js_space),
        SEARCH_MAX,
    );
    let pattern = (!words.is_empty()).then(|| like_pattern(&words));
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let order = if params.get("sort") == Some("latest") {
        "e.starts_on desc, e.id"
    } else {
        "e.starts_on, e.start_time nulls first, e.id"
    };
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let drafts = may_edit(&access);
    let rows: Vec<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from {FROM} where {FILTER} order by {order} limit $11 offset $12"
    )))
    .bind(&access.workspace_id)
    .bind(drafts)
    .bind(&today)
    .bind(&pattern)
    .bind(phase)
    .bind(kind)
    .bind(audience)
    .bind(from)
    .bind(to)
    .bind(club)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from {FROM} where {FILTER}"
    )))
    .bind(&access.workspace_id)
    .bind(drafts)
    .bind(&today)
    .bind(&pattern)
    .bind(phase)
    .bind(kind)
    .bind(audience)
    .bind(from)
    .bind(to)
    .bind(club)
    .fetch_one(&mut *conn)
    .await?;
    let events = rows
        .into_iter()
        .map(|row| row.present(&access, &today))
        .collect();
    Ok(Json(SchoolEventList { events, total }))
}

/// One event as the person asking sees it. A draft is not found for someone who may not change events.
pub(super) async fn get(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
) -> Result<SchoolEvent, AppError> {
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let row: Option<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from {FROM} where e.id = $1 and e.workspace_id = $2 and ($3 or e.status <> 'draft')"
    )))
    .bind(id)
    .bind(&access.workspace_id)
    .bind(may_edit(access))
    .fetch_optional(conn)
    .await?;
    row.map(|r| r.present(access, &today))
        .ok_or_else(|| ApiError::not_found(GONE).into())
}

/// One event.
#[utoipa::path(
    get,
    path = "/v1/events/{id}",
    tag = "events",
    params(("id" = String, Path, description = "The event")),
    responses(
        (status = 200, body = SchoolEventEnvelope),
        (status = 404, description = "Not an event of this institution, or a draft that is not theirs to see", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn one(
    State(state): State<AppState>,
    access: Permitted<EventsView>,
    Path(id): Path<String>,
) -> Result<Json<SchoolEventEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let event = get(tx.conn(), &access, &id).await?;
    Ok(Json(SchoolEventEnvelope { event }))
}

/// The people registered for an event, in the order they registered.
pub(super) async fn registrations_of(
    conn: &mut PgConnection,
    workspace: &str,
    event: &str,
) -> Result<Vec<EventRegistration>, sqlx::Error> {
    let rows: Vec<EventRegistrationRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {REGISTRATION_COLUMNS} from {REGISTRATION_FROM}
          where r.event_id = $1 and r.workspace_id = $2 order by r.created_at, r.id"
    )))
    .bind(event)
    .bind(workspace)
    .fetch_all(conn)
    .await?;
    Ok(rows.into_iter().map(EventRegistration::from).collect())
}

/// Who holds a place at an event, and who waits.
#[utoipa::path(
    get,
    path = "/v1/events/{id}/registrations",
    tag = "events",
    params(("id" = String, Path, description = "The event")),
    responses(
        (status = 200, body = EventRegistrationList),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn registrations(
    State(state): State<AppState>,
    access: Permitted<EventsView>,
    Path(id): Path<String>,
) -> Result<Json<EventRegistrationList>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    get(conn, &access, &id).await?;
    let registrations = registrations_of(conn, &access.workspace_id, &id).await?;
    let held = i64::try_from(
        registrations
            .iter()
            .filter(|r| r.status == "registered")
            .count(),
    )
    .unwrap_or(i64::MAX);
    let waiting = i64::try_from(registrations.len()).unwrap_or(i64::MAX) - held;
    Ok(Json(EventRegistrationList {
        registrations,
        registered: held,
        waitlisted: waiting,
    }))
}
