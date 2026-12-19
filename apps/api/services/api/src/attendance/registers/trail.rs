//! What a save writes besides the marks: the trail of changes, the timeline of each student, the
//! announcement of new absences and the record that a batch was applied.

use api_contract::ApiError;
use domain_academic::attendance::{Mark, MarkChange, describe_change};
use domain_core::idempotency::payload_hash;
use persistence::outbox::{self, NewEvent};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::attendance::model::Scope;
use crate::{
    error::AppError,
    extract::access::Access,
    shared::activity::{self, Entry},
};

/// Writes one correction per change and the same news on each student's timeline, in the
/// transaction of the save itself, so the count on the register and the timeline always agree.
pub(in crate::attendance) async fn write(
    conn: &mut PgConnection,
    access: &Access,
    scope: Scope<'_>,
    date: &str,
    trail: &[MarkChange],
    reason: &str,
    lesson_name: Option<&str>,
) -> Result<(), AppError> {
    for change in trail {
        sqlx::query(
            "insert into attendance_correction (id, workspace_id, class_id, section_id, entry_id, date, student_id,
                    prior_status, prior_note, new_status, new_note, reason, actor_id, actor_name)
             values ($1, $2, $3, $4, $5, $6::date, $7, $8, $9, $10, $11, $12, $13, $14)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&access.workspace_id)
        .bind(scope.class_id())
        .bind(scope.section_id())
        .bind(scope.entry_id())
        .bind(date)
        .bind(&change.student_id)
        .bind(&change.prior_status)
        .bind(&change.prior_note)
        .bind(change.new_status)
        .bind(&change.new_note)
        .bind(if change.prior_status.is_none() { "" } else { reason })
        .bind(&access.member_id)
        .bind(&access.user.name)
        .execute(&mut *conn)
        .await?;
        let mut details =
            json!({"date": date, "from": change.prior_status, "to": change.new_status});
        if let (Some(name), Some(map)) = (lesson_name, details.as_object_mut()) {
            map.insert("lesson".to_owned(), Value::from(name));
        }
        activity::log(
            conn,
            access,
            &Entry {
                target_type: "student",
                target_id: &change.student_id,
                kind: "attendance.corrected",
                summary: describe_change(
                    date,
                    change.prior_status.as_deref(),
                    change.new_status,
                    lesson_name,
                ),
                details,
            },
        )
        .await?;
    }
    Ok(())
}

/// The key a batch is recorded under: one per register, so the same batch id may travel to
/// another register.
pub(in crate::attendance) fn operation(scope: Scope<'_>, date: &str) -> String {
    match scope {
        Scope::Day(place) => format!(
            "attendance.register:{}:{}:{date}",
            place.class_id,
            place.section_id.as_deref().unwrap_or_default()
        ),
        Scope::Lesson(lesson) => format!("attendance.period-register:{}:{date}", lesson.entry_id),
    }
}

/// A fingerprint of what a save carries, independent of the order the students were named in.
pub(in crate::attendance) fn fingerprint(
    date: &str,
    entries: &[(String, Mark)],
    reason: &str,
) -> String {
    let mut marks: Vec<Value> = entries
        .iter()
        .map(|(id, mark)| json!([id, mark.status, mark.note]))
        .collect();
    marks.sort_by_key(ToString::to_string);
    payload_hash(&json!({"date": date, "entries": marks, "reason": reason}))
}

/// The register id and fingerprint an earlier delivery of this batch left, if there is one.
pub(in crate::attendance) async fn earlier(
    conn: &mut PgConnection,
    workspace: &str,
    operation: &str,
    key: &str,
) -> Result<Option<String>, AppError> {
    Ok(sqlx::query_scalar(
        "select payload_hash from idempotency_key
          where workspace_id = $1 and operation = $2 and key = $3 and expires_at > now()",
    )
    .bind(workspace)
    .bind(operation)
    .bind(key)
    .fetch_optional(conn)
    .await?)
}

/// Remembers that a batch was applied (or found to change nothing), so a resend is answered.
pub(in crate::attendance) async fn remember(
    conn: &mut PgConnection,
    workspace: &str,
    operation: &str,
    key: &str,
    hash: &str,
    register_id: &str,
) -> Result<(), AppError> {
    sqlx::query(
        "insert into idempotency_key (workspace_id, operation, key, payload_hash, resource_type, resource_id)
         values ($1, $2, $3, $4, 'attendance_register', $5)
         on conflict (workspace_id, operation, key) do update
            set payload_hash = excluded.payload_hash, resource_id = excluded.resource_id,
                expires_at = now() + interval '30 days'",
    )
    .bind(workspace)
    .bind(operation)
    .bind(key)
    .bind(hash)
    .bind(register_id)
    .execute(conn)
    .await?;
    Ok(())
}

/// The refusal for a batch id that was used for a different save.
pub(in crate::attendance) fn key_reused() -> AppError {
    ApiError::conflict(
        "idempotency-key-reused",
        "That batch was already used for different marks. Send these with a new batch id.",
    )
    .into()
}

/// Announces the students whose day became an absence, when the institution has switched the
/// notices on. The mail itself is sent by the worker that takes the event, never inside the save.
pub(in crate::attendance) async fn announce_absences(
    conn: &mut PgConnection,
    access: &Access,
    register_id: &str,
    date: &str,
    students: &[String],
) -> Result<(), AppError> {
    if students.is_empty() {
        return Ok(());
    }
    let on: Option<bool> = sqlx::query_scalar("select absence_alerts from workspace where id = $1")
        .bind(&access.workspace_id)
        .fetch_optional(&mut *conn)
        .await?;
    if on != Some(true) {
        return Ok(());
    }
    outbox::enqueue(
        conn,
        &NewEvent {
            workspace_id: &access.workspace_id,
            topic: "attendance.absence-recorded",
            aggregate_type: "attendance_register",
            aggregate_id: register_id,
            payload: &json!({"date": date, "studentIds": students}),
        },
    )
    .await?;
    Ok(())
}
