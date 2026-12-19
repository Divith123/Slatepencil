//! The steps of registering a person that the handlers share: finding who they are, what they
//! already hold, giving them a place or a spot on the waiting list, and moving the waiting up.

use api_contract::ApiError;
use axum::{
    Json,
    http::{HeaderValue, StatusCode},
    response::{IntoResponse, Response},
};
use domain_institution::events::{Place, Registrant, place};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    list::registrations_of,
    model::{EventRegistration, EventRegistrationOutcome},
    stored::Stored,
};
use crate::{
    error::AppError,
    extract::access::Access,
    http::record_id,
    shared::activity::{self, Entry, esc},
};

const PERSON_GONE: &str = "That person was not found.";
const NOT_REGISTERED: &str = "That person is not registered for this event.";

/// Gives a place to the first `count` people waiting, the earliest to wait first. Returns how many
/// were moved. The caller holds the event's lock, so no one else is counting places at the same time.
pub(super) async fn promote(
    conn: &mut PgConnection,
    workspace: &str,
    event: &str,
    count: i64,
) -> Result<i64, sqlx::Error> {
    if count <= 0 {
        return Ok(0);
    }
    let moved = sqlx::query(
        "update event_registration set status = 'registered'
          where id in (select id from event_registration
                        where event_id = $1 and workspace_id = $2 and status = 'waitlisted'
                        order by created_at, id limit $3)",
    )
    .bind(event)
    .bind(workspace)
    .bind(count)
    .execute(conn)
    .await?
    .rows_affected();
    Ok(i64::try_from(moved).unwrap_or(i64::MAX))
}

/// The one student or staff member a body names, never both.
pub(super) fn person_of(body: &Value) -> Result<(Registrant, String), AppError> {
    let read = |name: &str| {
        body.get(name)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|v| !v.is_empty())
    };
    match (read("studentId"), read("staffId")) {
        (Some(id), None) => Ok((Registrant::Student, record_id(id)?.to_owned())),
        (None, Some(id)) => Ok((Registrant::Staff, record_id(id)?.to_owned())),
        _ => Err(ApiError::invalid("Choose one student or one member of staff.").into()),
    }
}

/// Who is being registered, and the name the timeline uses for them.
pub(super) async fn find_person(
    conn: &mut PgConnection,
    workspace: &str,
    who: Registrant,
    id: &str,
) -> Result<(String, String), AppError> {
    let sql = match who {
        Registrant::Student => {
            "select trim(first_name || ' ' || last_name), status from student where id = $1 and workspace_id = $2"
        }
        Registrant::Staff => {
            "select trim(first_name || ' ' || last_name), status from staff_member where id = $1 and workspace_id = $2"
        }
    };
    let found: Option<(String, String)> = sqlx::query_as(sql)
        .bind(id)
        .bind(workspace)
        .fetch_optional(conn)
        .await?;
    match found {
        None => Err(ApiError::not_found(PERSON_GONE).into()),
        Some((name, status)) if status == "active" => Ok((id.to_owned(), name)),
        Some(_) => Err(ApiError::conflict(
            "not-active",
            "That person is no longer here, so they cannot be registered.",
        )
        .into()),
    }
}

pub(super) async fn one_registration(
    conn: &mut PgConnection,
    workspace: &str,
    event: &str,
    id: &str,
) -> Result<EventRegistration, AppError> {
    registrations_of(conn, workspace, event)
        .await?
        .into_iter()
        .find(|r| r.id == id)
        .ok_or_else(|| ApiError::not_found(NOT_REGISTERED).into())
}

pub(super) async fn note(
    conn: &mut PgConnection,
    access: &Access,
    who: Registrant,
    person: &str,
    kind: &str,
    summary: String,
    event: &str,
) -> Result<(), sqlx::Error> {
    activity::log(
        conn,
        access,
        &Entry {
            target_type: if who == Registrant::Student {
                "student"
            } else {
                "staff"
            },
            target_id: person,
            kind,
            summary,
            details: json!({"eventId": event}),
        },
    )
    .await
}

pub(super) fn column_of(who: Registrant) -> &'static str {
    if who == Registrant::Student {
        "student_id"
    } else {
        "staff_id"
    }
}

/// The entry this person already has for the event, if any.
pub(super) async fn entry_of(
    conn: &mut PgConnection,
    event: &str,
    who: Registrant,
    person: &str,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select id from event_registration where event_id = $1 and {} = $2",
        column_of(who)
    )))
    .bind(event)
    .bind(person)
    .fetch_optional(conn)
    .await
}

/// The answer to registering someone who already has an entry: that entry, changed in nothing.
pub(super) async fn replay(
    conn: &mut PgConnection,
    workspace: &str,
    event: &str,
    entry: &str,
) -> Result<Response, AppError> {
    let registration = one_registration(conn, workspace, event, entry).await?;
    let mut response = (
        StatusCode::OK,
        Json(EventRegistrationOutcome {
            registration: Some(registration),
            promoted: 0,
        }),
    )
        .into_response();
    response
        .headers_mut()
        .insert("idempotent-replay", HeaderValue::from_static("true"));
    Ok(response)
}

/// Gives the person a place if one is free and a spot on the waiting list if not, and records it on
/// their own timeline. The caller holds the event's lock, so the count it reads stays true.
pub(super) async fn take_place(
    conn: &mut PgConnection,
    access: &Access,
    stored: &Stored,
    who: Registrant,
    person: &str,
    name: &str,
    event: &str,
) -> Result<String, AppError> {
    let held: i64 = sqlx::query_scalar(
        "select count(*) from event_registration where event_id = $1 and status = 'registered'",
    )
    .bind(event)
    .fetch_one(&mut *conn)
    .await?;
    let given = place(stored.capacity, held);
    let entry = Uuid::new_v4().to_string();
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into event_registration (id, workspace_id, event_id, {}, status, created_by_id, created_by_name)
         values ($1, $2, $3, $4, $5, $6, $7)",
        column_of(who)
    )))
    .bind(&entry)
    .bind(&access.workspace_id)
    .bind(event)
    .bind(person)
    .bind(given.as_str())
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await?;
    let (kind, verb) = if given == Place::Registered {
        ("event.registered", "Registered for")
    } else {
        ("event.waitlisted", "Joined the waiting list for")
    };
    let summary = format!("{verb} {} ({})", esc(&stored.title), esc(name));
    note(conn, access, who, person, kind, summary, event).await?;
    Ok(entry)
}
