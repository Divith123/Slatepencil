//! What has happened to a record, and how much is attached to it.

use axum::{Json, extract::State};
use domain_institution::vocabulary::{Terms, say};
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::Value;
use sqlx::{FromRow, types::Json as Jsonb};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use utoipa::ToSchema;

use super::{
    attached::meetings,
    input,
    model::ISO,
    target::{Record, View},
};
use crate::{
    error::AppError,
    http::{Params, query_object},
    state::AppState,
    workspace::terms_of,
};

/// The timeline page size when none is asked for, and the most one page holds.
const PAGE_SIZE: i64 = 30;
const PAGE_MAX: i64 = 100;

/// One line of the timeline.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ActivityEntry {
    /// The entry.
    pub id: String,
    /// A dotted name such as `note.created`; the screen picks an icon by it.
    pub kind: String,
    /// What was done, without the doer, as a template holding `{concept}` placeholders.
    pub summary: String,
    /// Facts for the screen to link with.
    #[schema(value_type = Object)]
    pub details: Value,
    /// Who did it.
    pub actor_name: String,
    /// When, `toISOString()` form.
    pub created_at: String,
}

#[derive(FromRow)]
struct ActivityRow {
    id: String,
    kind: String,
    summary: String,
    details: Jsonb<Value>,
    actor_name: String,
    created_at: String,
}

/// A page of the timeline, newest first.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Timeline {
    /// The entries on this page.
    pub activity: Vec<ActivityEntry>,
    /// Whether older ones remain.
    pub has_more: bool,
}

/// The counts that sit on the tabs of a record.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    /// Notes.
    pub notes: i64,
    /// Tasks not yet done.
    pub open_tasks: i64,
    /// Files.
    pub files: i64,
    /// Meetings still to come, on the institution's clock.
    pub upcoming_meetings: i64,
}

/// The labels of the fields a line says were changed, said too; what was typed in them is left alone.
fn said_changes(mut details: Value, terms: &Terms) -> Value {
    if let Some(Value::Array(changes)) = details.get_mut("changes") {
        for change in changes {
            if let Some(label) = change
                .get("label")
                .and_then(Value::as_str)
                .map(|l| say(l, terms))
            {
                change["label"] = Value::String(label);
            }
        }
    }
    details
}

/// The moment `before` names, as `new Date(before)` reads the forms a client sends back: an
/// RFC 3339 time (`toISOString()` is one), or a bare day.
///
/// # Differs from the legacy
///
/// `Date` also reads many informal spellings ("Jan 1 2025"); those are ignored here, as an
/// unreadable value is by the legacy (the page is then not limited).
fn moment(before: &str) -> Option<OffsetDateTime> {
    let trimmed = before.trim();
    OffsetDateTime::parse(trimmed, &Rfc3339).ok().or_else(|| {
        let day = format!("{trimmed}T00:00:00Z");
        (trimmed.len() == 10)
            .then(|| OffsetDateTime::parse(&day, &Rfc3339).ok())
            .flatten()
    })
}

/// What has happened to the record, newest first.
///
/// Each line is stored as a template and said in the institution's words as it is read, so an
/// institution that changes its kind reads its whole history in its new words.
#[utoipa::path(
    get,
    path = "/v1/records/{target}/{id}/timeline",
    tag = "records",
    params(
        ("target" = String, Path, description = "students, staff or applicants"),
        ("id" = String, Path, description = "The record"),
        ("limit" = Option<i64>, Query, description = "1 to 200; at most 100 are returned; default 30"),
        ("before" = Option<String>, Query, description = "The createdAt of the last entry already shown"),
    ),
    responses(
        (status = 200, body = Timeline),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn timeline(
    State(state): State<AppState>,
    rec: Record<View>,
    params: Params,
) -> Result<Json<Timeline>, AppError> {
    let query = input::timeline_query(&query_object(&params))?;
    let limit = query
        .whole("limit")
        .map_or(PAGE_SIZE, |n| if n == 0 { PAGE_SIZE } else { n })
        .clamp(1, PAGE_MAX);
    let before = query.text("before").and_then(moment);
    let mut tx = TenantTx::begin(&state.pool, &rec.workspace_id).await?;
    let terms = terms_of(tx.conn(), &rec.workspace_id).await?;
    let rows: Vec<ActivityRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select id, kind, summary, details, actor_name, to_char(created_at, {ISO}) as created_at
           from record_activity
          where workspace_id = $1 and target_type = $2 and target_id = $3
            and ($4::timestamptz is null or created_at < ($4::timestamptz at time zone 'UTC'))
          order by created_at desc, id desc limit $5"
    )))
    .bind(&rec.workspace_id)
    .bind(rec.target.kind.name)
    .bind(&rec.target.id)
    .bind(before)
    .bind(limit + 1)
    .fetch_all(tx.conn())
    .await?;
    let shown = usize::try_from(limit).unwrap_or(usize::MAX);
    let has_more = rows.len() > shown;
    let activity = rows
        .into_iter()
        .take(shown)
        .map(|row| ActivityEntry {
            id: row.id,
            kind: row.kind,
            summary: say(&row.summary, &terms),
            details: said_changes(row.details.0, &terms),
            actor_name: row.actor_name,
            created_at: row.created_at,
        })
        .collect();
    Ok(Json(Timeline { activity, has_more }))
}

/// The counts shown on the tabs of a record.
#[utoipa::path(
    get,
    path = "/v1/records/{target}/{id}/summary",
    tag = "records",
    params(
        ("target" = String, Path, description = "students, staff or applicants"),
        ("id" = String, Path, description = "The record"),
    ),
    responses(
        (status = 200, body = Summary),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn summary(
    State(state): State<AppState>,
    rec: Record<View>,
) -> Result<Json<Summary>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &rec.workspace_id).await?;
    let conn = tx.conn();
    let (notes, open_tasks, files): (i64, i64, i64) = sqlx::query_as(
        "select (select count(*) from record_note where workspace_id = $1 and target_type = $2 and target_id = $3),
                (select count(*) from record_task where workspace_id = $1 and target_type = $2 and target_id = $3 and status <> 'done'),
                (select count(*) from record_file where workspace_id = $1 and target_type = $2 and target_id = $3)",
    )
    .bind(&rec.workspace_id)
    .bind(rec.target.kind.name)
    .bind(&rec.target.id)
    .fetch_one(&mut *conn)
    .await?;
    let upcoming = meetings::all(conn, &rec.access, &rec.target)
        .await?
        .iter()
        .filter(|m| m.phase == "upcoming")
        .count();
    Ok(Json(Summary {
        notes,
        open_tasks,
        files,
        upcoming_meetings: i64::try_from(upcoming).unwrap_or(i64::MAX),
    }))
}
