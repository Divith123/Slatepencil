//! One calendar for a range of days, from every source that owns a date: the school's own entries,
//! the terms of its years, exam papers, fee due dates and the person's open tasks. Each source is
//! read from its own records and only for the layers the person may see; nothing here writes.

use std::cmp::Ordering;

use api_contract::ApiError;
use authz::roles::can;
use axum::{Json, extract::State};
use domain_academic::calendar::{is_day_off, read_range};
use domain_core::names::compare_names;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use super::layers::{LAYERS, exams, fees, school, tasks, terms};
use crate::{
    error::AppError, extract::access::Permitted, http::Params, shared::policies::CalendarView,
    shared::workspace_now, state::AppState,
};

/// One item on the calendar. Dates and times are wall-clock values in the institution's zone.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CalendarItem {
    /// Unique across layers: `school:<id>`, `exams:<paperId>` and so on.
    pub key: String,
    /// `school`, `terms`, `exams`, `fees` or `tasks`.
    pub layer: &'static str,
    /// The school entry's own type; for other layers, the closest one.
    #[serde(rename = "type")]
    pub kind: String,
    /// What it is called.
    pub title: String,
    /// First day, inclusive.
    pub start_date: String,
    /// Last day, inclusive.
    pub end_date: String,
    /// `HH:MM`, or null when it lasts all day.
    pub start_time: Option<String>,
    /// `HH:MM`, or null when it lasts all day.
    pub end_time: Option<String>,
    /// Where.
    pub location: String,
    /// `everyone` or `staff`.
    pub audience: &'static str,
    /// More about it.
    pub description: String,
    /// The page that owns the item.
    pub href: Option<String>,
    /// A short second line.
    pub detail: String,
    /// Only for school entries the person asking may change.
    pub can_edit: bool,
}

/// A year the range touches.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct RangeYear {
    /// The year.
    pub id: String,
    /// Its name.
    pub name: String,
    /// First day.
    pub start_date: String,
    /// Last day.
    pub end_date: String,
    /// Whether entries may be added to it.
    pub editable: bool,
}

/// What `GET /v1/calendar` returns for a range of days.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CalendarRange {
    /// First day asked for.
    pub from: String,
    /// Last day asked for.
    pub to: String,
    /// Today on the institution's calendar.
    pub today: String,
    /// Everything with a date in the range.
    pub items: Vec<CalendarItem>,
    /// The layers the person may see.
    pub layers: Vec<&'static str>,
    /// Whether they may add and change school entries.
    pub can_edit: bool,
    /// The academic years the range touches.
    pub years: Vec<RangeYear>,
}

/// Days off lead, all-day items come before timed ones, then by start time, then by title.
fn within_a_day(a: &CalendarItem, b: &CalendarItem) -> Ordering {
    is_day_off(&b.kind)
        .cmp(&is_day_off(&a.kind))
        .then_with(|| a.start_time.is_some().cmp(&b.start_time.is_some()))
        .then_with(|| {
            a.start_time
                .as_deref()
                .unwrap_or("")
                .cmp(b.start_time.as_deref().unwrap_or(""))
        })
        .then_with(|| compare_names(&a.title, &b.title))
}

/// Everything with a date in a range: school entries, terms, exams, fee dues, own tasks.
#[utoipa::path(
    get,
    path = "/v1/calendar",
    tag = "calendar",
    params(
        ("from" = String, Query, description = "First day, YYYY-MM-DD"),
        ("to" = String, Query, description = "Last day, at most 62 days after `from`"),
    ),
    responses(
        (status = 200, body = CalendarRange),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn range(
    State(state): State<AppState>,
    access: Permitted<CalendarView>,
    params: Params,
) -> Result<Json<CalendarRange>, AppError> {
    let date = |name: &str| match params.get(name) {
        Some(v)
            if v.len() == 10
                && v.bytes().enumerate().all(|(i, b)| {
                    if i == 4 || i == 7 {
                        b == b'-'
                    } else {
                        b.is_ascii_digit()
                    }
                }) =>
        {
            Ok(v.to_owned())
        }
        _ => Err(ApiError::invalid("Use a date written as YYYY-MM-DD.")),
    };
    let (from, to) = (date("from")?, date("to")?);
    let (from, to) = read_range(&from, &to).map_err(ApiError::invalid)?;
    let layers: Vec<&'static str> = LAYERS
        .iter()
        .filter(|(_, permission)| permission.is_none_or(|p| can(&access.role, p)))
        .map(|(layer, _)| *layer)
        .collect();
    let can_edit = can(&access.role, "calendar.edit");

    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let years: Vec<RangeYear> = sqlx::query_as(
        "select id, name, start_date::text as start_date, end_date::text as end_date, not (closed_at is not null and reopened_at is null) as editable
           from academic_year where workspace_id = $1 and start_date <= $3::date and end_date >= $2::date order by start_date, id",
    )
    .bind(&access.workspace_id)
    .bind(&from)
    .bind(&to)
    .fetch_all(&mut *conn)
    .await?;
    let mut items = Vec::new();
    if layers.contains(&"school") {
        items.extend(school(conn, &access.workspace_id, &from, &to, can_edit).await?);
    }
    if layers.contains(&"terms") {
        items.extend(terms(conn, &access.workspace_id, &from, &to).await?);
    }
    if layers.contains(&"exams") {
        items.extend(exams(conn, &access.workspace_id, &from, &to).await?);
    }
    if layers.contains(&"fees") {
        items.extend(fees(conn, &access.workspace_id, &from, &to).await?);
    }
    if layers.contains(&"tasks") {
        items.extend(tasks(conn, &access, &from, &to).await?);
    }
    items.sort_by(|a, b| {
        a.start_date
            .cmp(&b.start_date)
            .then_with(|| within_a_day(a, b))
    });
    Ok(Json(CalendarRange {
        from,
        to,
        today,
        items,
        layers,
        can_edit,
        years,
    }))
}
