//! Meetings about a record: scheduled, held, cancelled and removed.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::json;
use sqlx::{PgConnection, types::Json as Jsonb};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::records::{
    fields::read_meeting,
    input,
    model::{MEETING_COLUMNS, Meeting, MeetingRow, now_at},
    target::{Edit, Record, Target, View, require_change},
};
use crate::{
    error::AppError,
    extract::access::Access,
    http::{Done, JsonBody, record_id},
    shared::activity::{self, Entry, esc},
    state::AppState,
};

/// The meetings about a record.
#[derive(Debug, Serialize, ToSchema)]
pub struct MeetingList {
    /// Upcoming ones soonest first, then past ones, latest first.
    pub meetings: Vec<Meeting>,
}

/// One meeting.
#[derive(Debug, Serialize, ToSchema)]
pub struct MeetingEnvelope {
    /// The meeting.
    pub meeting: Meeting,
}

fn missing() -> AppError {
    ApiError::not_found("That meeting was not found.").into()
}

async fn find(
    conn: &mut PgConnection,
    access: &Access,
    target: &Target,
    id: &str,
) -> Result<MeetingRow, AppError> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {MEETING_COLUMNS} from record_meeting
          where workspace_id = $1 and target_type = $2 and target_id = $3 and id = $4 for update"
    )))
    .bind(&access.workspace_id)
    .bind(target.kind.name)
    .bind(&target.id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(missing)
}

/// Every meeting about the record, upcoming first (soonest first) and then past (latest first).
/// Meetings that start together keep the order they were made in when upcoming and the reverse when
/// past, which is where the legacy's sort left them.
///
/// # Errors
///
/// The database error.
pub(in crate::records) async fn all(
    conn: &mut PgConnection,
    access: &Access,
    target: &Target,
) -> Result<Vec<Meeting>, sqlx::Error> {
    let rows: Vec<MeetingRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {MEETING_COLUMNS} from record_meeting
          where workspace_id = $1 and target_type = $2 and target_id = $3
          order by created_at asc, id asc"
    )))
    .bind(&access.workspace_id)
    .bind(target.kind.name)
    .bind(&target.id)
    .fetch_all(&mut *conn)
    .await?;
    let (today, time) = now_at(conn, &access.workspace_id).await?;
    let (mut upcoming, mut past): (Vec<Meeting>, Vec<Meeting>) = rows
        .into_iter()
        .map(|row| row.present(access, target, &today, &time))
        .partition(|meeting| meeting.phase == "upcoming");
    let when = |m: &Meeting| format!("{} {}", m.held_on, m.start_time);
    upcoming.sort_by_key(when);
    past.reverse();
    past.sort_by_key(|m| std::cmp::Reverse(when(m)));
    upcoming.extend(past);
    Ok(upcoming)
}

/// Meetings about the record: upcoming first, then past.
#[utoipa::path(
    get,
    path = "/v1/records/{target}/{id}/meetings",
    tag = "records",
    params(
        ("target" = String, Path, description = "students, staff or applicants"),
        ("id" = String, Path, description = "The record"),
    ),
    responses(
        (status = 200, body = MeetingList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::records) async fn list(
    State(state): State<AppState>,
    rec: Record<View>,
) -> Result<Json<MeetingList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &rec.workspace_id).await?;
    let meetings = all(tx.conn(), &rec.access, &rec.target).await?;
    Ok(Json(MeetingList { meetings }))
}

/// Schedule a meeting.
#[utoipa::path(
    post,
    path = "/v1/records/{target}/{id}/meetings",
    tag = "records",
    params(
        ("target" = String, Path, description = "students, staff or applicants"),
        ("id" = String, Path, description = "The record"),
    ),
    request_body(content = Value, description = "title, heldOn, startTime, endTime; location?, notes?, status?, attendees?"),
    responses(
        (status = 201, body = MeetingEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::records) async fn create(
    State(state): State<AppState>,
    rec: Record<Edit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<MeetingEnvelope>), AppError> {
    let kept = input::meeting_body(&body)?;
    let values = read_meeting(&kept.0, true, None).map_err(ApiError::invalid)?;
    let mut tx = TenantTx::begin(&state.pool, &rec.workspace_id).await?;
    let conn = tx.conn();
    let id = Uuid::new_v4().to_string();
    let title = values.title.clone().unwrap_or_default();
    let held_on = values.held_on.clone().unwrap_or_default();
    let start = values.start_time.clone().unwrap_or_default();
    sqlx::query(
        "insert into record_meeting (id, workspace_id, target_type, target_id, title, held_on, start_time, end_time,
                location, status, notes, attendees, created_by_id, created_by_name, created_at, updated_at)
         values ($1, $2, $3, $4, $5, $6::date, $7, $8, $9, $10, $11, $12, $13, $14,
                 now() at time zone 'utc', now() at time zone 'utc')",
    )
    .bind(&id)
    .bind(&rec.workspace_id)
    .bind(rec.target.kind.name)
    .bind(&rec.target.id)
    .bind(&title)
    .bind(&held_on)
    .bind(&start)
    .bind(values.end_time.clone().unwrap_or_default())
    .bind(values.location.clone().unwrap_or_default())
    .bind(values.status.clone().unwrap_or_else(|| "scheduled".to_owned()))
    .bind(values.notes.clone().unwrap_or_default())
    .bind(Jsonb(json!(values.attendees.clone().unwrap_or_default())))
    .bind(&rec.member_id)
    .bind(&rec.user.name)
    .execute(&mut *conn)
    .await?;
    activity::log(
        conn,
        &rec.access,
        &Entry {
            target_type: rec.target.kind.name,
            target_id: &rec.target.id,
            kind: "meeting.scheduled",
            summary: format!("scheduled the meeting “{}”", esc(&title)),
            details: json!({"meetingId": id, "heldOn": held_on, "startTime": start}),
        },
    )
    .await?;
    let row = find(conn, &rec.access, &rec.target, &id).await?;
    let (today, time) = now_at(conn, &rec.workspace_id).await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(MeetingEnvelope {
            meeting: row.present(&rec.access, &rec.target, &today, &time),
        }),
    ))
}

/// Change, hold or cancel a meeting. Only the person who added it, or someone who may delete such records.
#[utoipa::path(
    patch,
    path = "/v1/records/{target}/{id}/meetings/{meetingId}",
    tag = "records",
    params(
        ("target" = String, Path, description = "students, staff or applicants"),
        ("id" = String, Path, description = "The record"),
        ("meetingId" = String, Path, description = "The meeting"),
    ),
    request_body(content = Value, description = "any of title, heldOn, startTime, endTime, location, notes, status, attendees"),
    responses(
        (status = 200, body = MeetingEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::records) async fn change(
    State(state): State<AppState>,
    rec: Record<Edit>,
    Path((_, _, meeting_id)): Path<(String, String, String)>,
    JsonBody(body): JsonBody,
) -> Result<Json<MeetingEnvelope>, AppError> {
    record_id(&meeting_id)?;
    let kept = input::meeting_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &rec.workspace_id).await?;
    let conn = tx.conn();
    let current = find(conn, &rec.access, &rec.target, &meeting_id).await?;
    require_change(
        &rec.access,
        current.created_by_id.as_deref(),
        rec.target.kind,
    )?;
    let values = read_meeting(
        &kept.0,
        false,
        Some((&current.start_time, &current.end_time)),
    )
    .map_err(ApiError::invalid)?;
    if !values.is_empty() {
        sqlx::query(
            "update record_meeting set
                title = coalesce($2::text, title), held_on = coalesce($3::date, held_on),
                start_time = coalesce($4::text, start_time), end_time = coalesce($5::text, end_time),
                location = coalesce($6::text, location), status = coalesce($7::text, status),
                notes = coalesce($8::text, notes), attendees = coalesce($9::jsonb, attendees),
                updated_at = now() at time zone 'utc'
              where id = $1",
        )
        .bind(&meeting_id)
        .bind(values.title.as_deref())
        .bind(values.held_on.as_deref())
        .bind(values.start_time.as_deref())
        .bind(values.end_time.as_deref())
        .bind(values.location.as_deref())
        .bind(values.status.as_deref())
        .bind(values.notes.as_deref())
        .bind(values.attendees.as_ref().map(|list| Jsonb(json!(list))))
        .execute(&mut *conn)
        .await?;
    }
    let row = find(conn, &rec.access, &rec.target, &meeting_id).await?;
    if let Some(status) = values.status.as_deref().filter(|s| *s != current.status) {
        let title = esc(&row.title);
        let summary = match status {
            "completed" => format!("marked the meeting “{title}” as held"),
            "cancelled" => format!("cancelled the meeting “{title}”"),
            _ => format!("rescheduled the meeting “{title}”"),
        };
        activity::log(
            conn,
            &rec.access,
            &Entry {
                target_type: rec.target.kind.name,
                target_id: &rec.target.id,
                kind: &format!("meeting.{status}"),
                summary,
                details: json!({"meetingId": row.id}),
            },
        )
        .await?;
    }
    let (today, time) = now_at(conn, &rec.workspace_id).await?;
    tx.commit().await?;
    Ok(Json(MeetingEnvelope {
        meeting: row.present(&rec.access, &rec.target, &today, &time),
    }))
}

/// Delete a meeting.
#[utoipa::path(
    delete,
    path = "/v1/records/{target}/{id}/meetings/{meetingId}",
    tag = "records",
    params(
        ("target" = String, Path, description = "students, staff or applicants"),
        ("id" = String, Path, description = "The record"),
        ("meetingId" = String, Path, description = "The meeting"),
    ),
    responses(
        (status = 200, body = Done),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::records) async fn remove(
    State(state): State<AppState>,
    rec: Record<Edit>,
    Path((_, _, meeting_id)): Path<(String, String, String)>,
) -> Result<Json<Done>, AppError> {
    record_id(&meeting_id)?;
    let mut tx = TenantTx::begin(&state.pool, &rec.workspace_id).await?;
    let conn = tx.conn();
    let current = find(conn, &rec.access, &rec.target, &meeting_id).await?;
    require_change(
        &rec.access,
        current.created_by_id.as_deref(),
        rec.target.kind,
    )?;
    sqlx::query("delete from record_meeting where id = $1")
        .bind(&meeting_id)
        .execute(&mut *conn)
        .await?;
    activity::log(
        conn,
        &rec.access,
        &Entry {
            target_type: rec.target.kind.name,
            target_id: &rec.target.id,
            kind: "meeting.deleted",
            summary: format!("deleted the meeting “{}”", esc(&current.title)),
            details: json!({}),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Json(Done::ok()))
}
