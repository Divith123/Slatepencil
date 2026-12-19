//! Taking a place at an event, giving it up, being marked present, and the waiting list.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use domain_institution::events::{
    Registrant, audience_admits, can_check_in, can_edit, can_register, freed_places,
};
use persistence::tenant::TenantTx;
use serde_json::Value;

use super::{
    EventsEdit,
    input::refuse,
    model::{EventRegistrationEnvelope, EventRegistrationOutcome},
    places::{
        entry_of, find_person, note, one_registration, person_of, promote, replay, take_place,
    },
    stored::lock,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, record_id},
    shared::{activity::esc, workspace_now},
    state::AppState,
};

/// Register a student or a member of staff for an event.
///
/// The person is the institution's own record, never a copy. Everyone holds a place until they are
/// all taken, and then the waiting list takes the rest, in order. Registering someone who already
/// has an entry answers with that entry (200, `Idempotent-Replay: true`), so a retry changes nothing.
#[utoipa::path(
    post,
    path = "/v1/events/{id}/registrations",
    tag = "events",
    params(("id" = String, Path, description = "The event")),
    request_body(content = Value, description = "studentId or staffId (exactly one)"),
    responses(
        (status = 201, description = "A place, or a spot on the waiting list", body = EventRegistrationOutcome),
        (status = 200, description = "Already registered", body = EventRegistrationOutcome),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such event, student or member of staff in this institution", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The event is not open for registration, is not for this person, or the person has left", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn register(
    State(state): State<AppState>,
    access: Permitted<EventsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Response, AppError> {
    record_id(&id)?;
    let (who, person) = person_of(&body)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let stored = lock(conn, workspace, &id).await?;
    let (person, name) = find_person(conn, workspace, who, &person).await?;
    if let Some(earlier) = entry_of(conn, &id, who, &person).await? {
        return replay(conn, workspace, &id, &earlier).await;
    }
    let today = workspace_now::today(conn, workspace).await?;
    can_register(
        stored.phase(&today),
        stored.closes_on.as_deref(),
        &stored.ends_on,
        &today,
    )
    .map_err(|e| refuse(&e))?;
    audience_admits(&stored.audience, who).map_err(|e| refuse(&e))?;
    let entry = take_place(conn, &access, &stored, who, &person, &name, &id).await?;
    let registration = one_registration(conn, workspace, &id, &entry).await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(EventRegistrationOutcome {
            registration: Some(registration),
            promoted: 0,
        }),
    )
        .into_response())
}

/// Take a person off an event. If they held a place, the first person waiting is given it.
#[utoipa::path(
    delete,
    path = "/v1/events/{id}/registrations/{registrationId}",
    tag = "events",
    params(
        ("id" = String, Path, description = "The event"),
        ("registrationId" = String, Path, description = "The registration"),
    ),
    responses(
        (status = 200, body = EventRegistrationOutcome),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The event is over or cancelled", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn unregister(
    State(state): State<AppState>,
    access: Permitted<EventsEdit>,
    Path((id, registration)): Path<(String, String)>,
) -> Result<Json<EventRegistrationOutcome>, AppError> {
    record_id(&id)?;
    record_id(&registration)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let stored = lock(conn, workspace, &id).await?;
    let today = workspace_now::today(conn, workspace).await?;
    can_edit(stored.phase(&today)).map_err(|e| refuse(&e))?;
    let entry = one_registration(conn, workspace, &id, &registration).await?;
    sqlx::query("delete from event_registration where id = $1")
        .bind(&registration)
        .execute(&mut *conn)
        .await?;
    let who = if entry.kind == "student" {
        Registrant::Student
    } else {
        Registrant::Staff
    };
    note(
        conn,
        &access,
        who,
        &entry.person_id,
        "event.unregistered",
        format!("Taken off {} ({})", esc(&stored.title), esc(&entry.name)),
        &id,
    )
    .await?;
    let promoted = if entry.status == "registered" {
        let held: i64 = sqlx::query_scalar(
            "select count(*) from event_registration where event_id = $1 and status = 'registered'",
        )
        .bind(&id)
        .fetch_one(&mut *conn)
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
            freed_places(stored.capacity, held, waiting),
        )
        .await?
    } else {
        0
    };
    tx.commit().await?;
    Ok(Json(EventRegistrationOutcome {
        registration: None,
        promoted,
    }))
}

/// Mark a person present at an event, or take the mark back. Only someone who holds a place can be
/// marked, and only once the event has started.
#[utoipa::path(
    put,
    path = "/v1/events/{id}/registrations/{registrationId}/attendance",
    tag = "events",
    params(
        ("id" = String, Path, description = "The event"),
        ("registrationId" = String, Path, description = "The registration"),
    ),
    request_body(content = Value, description = "present: true or false"),
    responses(
        (status = 200, body = EventRegistrationEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The event has not started, was cancelled, or the person is on the waiting list", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn attendance(
    State(state): State<AppState>,
    access: Permitted<EventsEdit>,
    Path((id, registration)): Path<(String, String)>,
    JsonBody(body): JsonBody,
) -> Result<Json<EventRegistrationEnvelope>, AppError> {
    record_id(&id)?;
    record_id(&registration)?;
    let present = body
        .get("present")
        .and_then(Value::as_bool)
        .ok_or_else(|| ApiError::invalid("Say whether the person is present."))?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let stored = lock(conn, workspace, &id).await?;
    let today = workspace_now::today(conn, workspace).await?;
    can_check_in(stored.phase(&today)).map_err(|e| refuse(&e))?;
    let entry = one_registration(conn, workspace, &id, &registration).await?;
    if entry.status != "registered" {
        return Err(ApiError::conflict(
            "event-state",
            "That person is on the waiting list, so they cannot be marked present.",
        )
        .into());
    }
    sqlx::query(
        "update event_registration
            set checked_in_at = case when $2 then coalesce(checked_in_at, now()) end,
                checked_in_by_name = case when $2 then $3 else '' end
          where id = $1",
    )
    .bind(&registration)
    .bind(present)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await?;
    let who = if entry.kind == "student" {
        Registrant::Student
    } else {
        Registrant::Staff
    };
    if present != entry.checked_in_at.is_some() {
        note(
            conn,
            &access,
            who,
            &entry.person_id,
            if present {
                "event.attended"
            } else {
                "event.absence-corrected"
            },
            format!(
                "{} {} ({})",
                if present {
                    "Marked present at"
                } else {
                    "Present mark taken back at"
                },
                esc(&stored.title),
                esc(&entry.name)
            ),
            &id,
        )
        .await?;
    }
    let registration = one_registration(conn, workspace, &id, &registration).await?;
    tx.commit().await?;
    Ok(Json(EventRegistrationEnvelope { registration }))
}
