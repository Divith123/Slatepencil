//! Writing events: a new one, a change, and taking a draft away.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
};
use domain_core::idempotency::{IdempotencyKey, payload_hash};
use domain_institution::events::{
    EventFields, can_delete, can_edit, check_capacity_change, freed_places,
};
use persistence::tenant::TenantTx;
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool, error::DatabaseError};
use uuid::Uuid;

use super::{
    EventsDelete, EventsEdit,
    input::{Change, Patch, defaults, refuse},
    list::get,
    model::SchoolEventEnvelope,
    places::promote,
    stored::lock,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    fees::request::replay::{earlier_attempt, remember},
    http::{Done, JsonBody, record_id},
    shared::{
        activity::{self, Entry, esc},
        workspace_now,
    },
    state::AppState,
};

const OPERATION: &str = "events.create";
const CLUB_MISSING: &str = "Choose a club from the list.";

/// The club must be one of this institution's live clubs.
async fn club_of(
    conn: &mut PgConnection,
    workspace: &str,
    change: &Change<String>,
) -> Result<Option<Option<String>>, AppError> {
    match change {
        Change::Keep => Ok(None),
        Change::Clear => Ok(Some(None)),
        Change::Set(id) => {
            record_id(id).map_err(|_| ApiError::invalid(CLUB_MISSING))?;
            let found: Option<String> = sqlx::query_scalar(
                "select id from club where id = $1 and workspace_id = $2 and status = 'active'",
            )
            .bind(id)
            .bind(workspace)
            .fetch_optional(conn)
            .await?;
            found
                .map(|club| Some(Some(club)))
                .ok_or_else(|| ApiError::invalid(CLUB_MISSING).into())
        }
    }
}

fn fingerprint(fields: &EventFields, club: Option<&str>) -> String {
    payload_hash(&json!({
        "title": fields.title, "kind": fields.kind, "description": fields.description,
        "venue": fields.venue, "audience": fields.audience, "startsOn": fields.starts_on,
        "endsOn": fields.ends_on, "startTime": fields.start_time, "endTime": fields.end_time,
        "capacity": fields.capacity, "closesOn": fields.closes_on, "clubId": club,
    }))
}

fn replied(event: super::model::SchoolEvent, status: StatusCode, replay: bool) -> Response {
    let mut response = (status, Json(SchoolEventEnvelope { event })).into_response();
    if replay {
        response
            .headers_mut()
            .insert("idempotent-replay", HeaderValue::from_static("true"));
    }
    response
}

async fn replay_of(
    state: &AppState,
    access: &Access,
    resource: &str,
) -> Result<Response, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let event = get(tx.conn(), access, resource).await?;
    Ok(replied(event, StatusCode::OK, true))
}

async fn earlier(
    pool: &PgPool,
    workspace: &str,
    key: &IdempotencyKey,
    print: &str,
) -> Result<Option<String>, AppError> {
    earlier_attempt(pool, workspace, OPERATION, key, print, "event").await
}

/// Write an event, as a draft.
///
/// Send an `Idempotency-Key` header so a retry after a timeout answers with the event the first send
/// made instead of making a second. Reusing a key for a different event is a 409.
#[utoipa::path(
    post,
    path = "/v1/events",
    tag = "events",
    request_body(content = Value, description = "title; kind? (event or competition), description?, venue?, audience? (everyone, students or staff), startsOn, endsOn?, startTime?, endTime?, capacity?, closesOn?, clubId?"),
    params(("Idempotency-Key" = Option<String>, Header, description = "8 to 64 of A-Z a-z 0-9 . _ : -")),
    responses(
        (status = 201, body = SchoolEventEnvelope),
        (status = 200, description = "A retry of an attempt that had already landed", body = SchoolEventEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The key was used for a different event", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn create(
    State(state): State<AppState>,
    access: Permitted<EventsEdit>,
    headers: HeaderMap,
    JsonBody(body): JsonBody,
) -> Result<Response, AppError> {
    let patch = Patch::read(&body)?;
    let club_change = patch.club_id.clone();
    let fields = patch.apply(defaults()).map_err(|e| refuse(&e))?;
    let key = headers
        .get("idempotency-key")
        .and_then(|v| v.to_str().ok())
        .map(IdempotencyKey::parse)
        .transpose()
        .map_err(|e| ApiError::invalid(e.to_string()))?;
    let workspace = access.workspace_id.as_str();
    let club_id = match &club_change {
        Change::Set(id) => Some(id.as_str()),
        _ => None,
    };
    let print = fingerprint(&fields, club_id);
    if let Some(key) = &key
        && let Some(resource) = earlier(&state.pool, workspace, key, &print).await?
    {
        return replay_of(&state, &access, &resource).await;
    }
    let id = Uuid::new_v4().to_string();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let club = club_of(conn, workspace, &club_change).await?.flatten();
    let inserted = sqlx::query(
        "insert into event (id, workspace_id, club_id, title, kind, description, venue, audience,
                starts_on, ends_on, start_time, end_time, capacity, closes_on, created_by_id, created_by_name)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9::date, $10::date, $11, $12, $13, $14::date, $15, $16)",
    )
    .bind(&id)
    .bind(workspace)
    .bind(&club)
    .bind(&fields.title)
    .bind(&fields.kind)
    .bind(&fields.description)
    .bind(&fields.venue)
    .bind(&fields.audience)
    .bind(&fields.starts_on)
    .bind(&fields.ends_on)
    .bind(&fields.start_time)
    .bind(&fields.end_time)
    .bind(fields.capacity)
    .bind(&fields.closes_on)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await;
    inserted?;
    activity::log(
        conn,
        &access,
        &Entry {
            target_type: "event",
            target_id: &id,
            kind: "event.created",
            summary: format!("Drafted the event {}", esc(&fields.title)),
            details: json!({"eventId": id}),
        },
    )
    .await?;
    if let Some(key) = &key {
        remember(conn, workspace, OPERATION, key, &print, ("event", &id)).await?;
    }
    let committed = tx.commit().await;
    if let Err(error) = committed {
        // Two sends of one key at the same moment: the second finds the first already there.
        if is_unique(&error)
            && let Some(key) = &key
            && let Some(resource) = earlier(&state.pool, workspace, key, &print).await?
        {
            return replay_of(&state, &access, &resource).await;
        }
        return Err(error.into());
    }
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let event = get(tx.conn(), &access, &id).await?;
    Ok(replied(event, StatusCode::CREATED, false))
}

fn is_unique(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .is_some_and(DatabaseError::is_unique_violation)
}

/// Change an event.
///
/// Send the `revision` the tab last read: if someone changed the event since, the answer is a 409
/// and nothing is overwritten. A field left out stays as it is; `null` clears an optional one.
#[utoipa::path(
    patch,
    path = "/v1/events/{id}",
    tag = "events",
    params(("id" = String, Path, description = "The event")),
    request_body(content = Value, description = "Any of the fields of a new event, and revision?"),
    responses(
        (status = 200, body = SchoolEventEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The event changed since the tab read it, is over or cancelled, or the capacity is under those registered", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn update(
    State(state): State<AppState>,
    access: Permitted<EventsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<SchoolEventEnvelope>, AppError> {
    record_id(&id)?;
    let patch = Patch::read(&body)?;
    let seen = body.get("revision").and_then(Value::as_i64);
    let club_change = patch.club_id.clone();
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let stored = lock(conn, workspace, &id).await?;
    if seen.is_some_and(|r| r != i64::from(stored.revision)) {
        return Err(ApiError::conflict(
            "event-changed",
            "Someone changed this event since you opened it. Reload to see their changes.",
        )
        .into());
    }
    let today = workspace_now::today(conn, workspace).await?;
    can_edit(stored.phase(&today)).map_err(|e| refuse(&e))?;
    let fields = patch.apply(stored.fields()).map_err(|e| refuse(&e))?;
    let registered: i64 = sqlx::query_scalar(
        "select count(*) from event_registration where event_id = $1 and status = 'registered'",
    )
    .bind(&id)
    .fetch_one(&mut *conn)
    .await?;
    check_capacity_change(fields.capacity, registered).map_err(|e| refuse(&e))?;
    let club = club_of(conn, workspace, &club_change).await?;
    sqlx::query(
        "update event set title = $2, kind = $3, description = $4, venue = $5, audience = $6,
                starts_on = $7::date, ends_on = $8::date, start_time = $9, end_time = $10,
                capacity = $11, closes_on = $12::date,
                club_id = case when $13 then $14 else club_id end,
                revision = revision + 1, updated_at = now()
          where id = $1",
    )
    .bind(&id)
    .bind(&fields.title)
    .bind(&fields.kind)
    .bind(&fields.description)
    .bind(&fields.venue)
    .bind(&fields.audience)
    .bind(&fields.starts_on)
    .bind(&fields.ends_on)
    .bind(&fields.start_time)
    .bind(&fields.end_time)
    .bind(fields.capacity)
    .bind(&fields.closes_on)
    .bind(club.is_some())
    .bind(club.flatten())
    .execute(&mut *conn)
    .await?;
    let waiting: i64 = sqlx::query_scalar(
        "select count(*) from event_registration where event_id = $1 and status = 'waitlisted'",
    )
    .bind(&id)
    .fetch_one(&mut *conn)
    .await?;
    promote(
        conn,
        workspace,
        &id,
        freed_places(fields.capacity, registered, waiting),
    )
    .await?;
    activity::log(
        conn,
        &access,
        &Entry {
            target_type: "event",
            target_id: &id,
            kind: "event.updated",
            summary: format!("Changed the event {}", esc(&fields.title)),
            details: json!({"eventId": id, "revision": stored.revision + 1}),
        },
    )
    .await?;
    let event = get(conn, &access, &id).await?;
    tx.commit().await?;
    Ok(Json(SchoolEventEnvelope { event }))
}

/// Delete a draft or a cancelled event. A published event is cancelled instead, so the people
/// registered are told and the record stays.
#[utoipa::path(
    delete,
    path = "/v1/events/{id}",
    tag = "events",
    params(("id" = String, Path, description = "The event")),
    responses(
        (status = 200, body = Done),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The event is published", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn remove(
    State(state): State<AppState>,
    access: Permitted<EventsDelete>,
    Path(id): Path<String>,
) -> Result<Json<Done>, AppError> {
    record_id(&id)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let stored = lock(conn, workspace, &id).await?;
    let today = workspace_now::today(conn, workspace).await?;
    can_delete(stored.phase(&today)).map_err(|e| refuse(&e))?;
    sqlx::query("delete from event where id = $1")
        .bind(&id)
        .execute(&mut *conn)
        .await?;
    activity::log(
        conn,
        &access,
        &Entry {
            target_type: "event",
            target_id: &id,
            kind: "event.deleted",
            summary: format!("Deleted the event {}", esc(&stored.title)),
            details: json!({"eventId": id}),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Json(Done::ok()))
}
