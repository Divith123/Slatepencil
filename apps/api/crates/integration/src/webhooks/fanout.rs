//! From one announced event to one delivery per endpoint that asked for it.

use persistence::outbox::Leased;
use serde_json::json;
use sqlx::PgPool;

/// The ISO form of a moment, as the legacy printed an event's `timestamp`.
const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#;

/// Writes a delivery for every active endpoint of the event's workspace that subscribed to its
/// topic. The delivery's event id is made from the outbox row's id, so running this again for the
/// same event adds nothing: the unique index on `(webhook_id, event_id)` turns the repeat into a
/// no-op. Returns how many deliveries were new.
///
/// The body a receiver gets is `{"type", "timestamp", "data"}`: the topic, when the change was
/// committed, and the thin facts the outbox row holds. Receivers fetch the record themselves, with
/// their own key and the scope it was given.
///
/// # Errors
///
/// The database error; the outbox row is then retried.
pub async fn fan_out(pool: &PgPool, event: &Leased) -> Result<u64, sqlx::Error> {
    let event_id = format!("evt_{}", event.id);
    let sql = format!(
        "insert into integration_delivery (id, workspace_id, webhook_id, event_id, type, payload, next_attempt_at, created_at)
         select gen_random_uuid()::text, w.workspace_id, w.id, $2, $3,
                jsonb_build_object('type', $3::text,
                                   'timestamp', to_char($5::timestamptz at time zone 'UTC', {ISO}),
                                   'data', $4::jsonb),
                now() at time zone 'utc', now() at time zone 'utc'
           from integration_webhook w
          where w.workspace_id = $1 and w.status = 'active' and w.events @> jsonb_build_array($3::text)
         on conflict (webhook_id, event_id) where resend_of is null do nothing"
    );
    let done = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(&event.workspace_id)
        .bind(&event_id)
        .bind(&event.topic)
        .bind(json!(event.payload))
        .bind(event.created_at)
        .execute(pool)
        .await?;
    Ok(done.rows_affected())
}
