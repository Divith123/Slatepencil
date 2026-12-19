//! What a handler writes on the event it holds, so that running it again changes nothing.
//!
//! An event can reach a handler more than once: the worker may die after the effect and before the
//! acknowledgement. A handler that fans out to several receivers (a mail per guardian) records each
//! one it has served in the event's payload, and skips those on the next attempt. A handler that was
//! handed a secret (an invitation token) removes it in the same statement once the secret has been
//! used, so it does not sit in the table until the row is forgotten.
//!
//! Every write is fenced like an acknowledgement: it changes nothing once the lease has moved on.

use persistence::outbox::Leased;
use sqlx::{PgPool, types::JsonValue};

/// A change to an event's payload.
#[derive(Debug, Clone, Copy, Default)]
pub struct Change<'a> {
    /// Adds `item` to the array under `key` (created when missing).
    pub append: Option<(&'a str, &'a str)>,
    /// Removes these keys.
    pub remove: &'a [&'a str],
}

/// Applies `change` to the payload of the event `event` holds a lease on. `false` means the lease
/// was lost, or the event was already finished, and nothing changed.
///
/// # Errors
///
/// The database error.
pub async fn apply(
    pool: &PgPool,
    event: &Leased,
    change: &Change<'_>,
) -> Result<bool, sqlx::Error> {
    let (key, item) = change.append.unzip();
    let remove: Vec<&str> = change.remove.to_vec();
    let done = sqlx::query(
        "update outbox_event
            set payload = case when $4::text is null then payload - $3::text[]
                else jsonb_set(payload - $3::text[], array[$4::text],
                               coalesce(payload -> $4::text, '[]'::jsonb) || to_jsonb($5::text)) end
          where id = $1 and fence = $2 and delivered_at is null and dead_at is null",
    )
    .bind(event.id)
    .bind(event.fence)
    .bind(&remove)
    .bind(key)
    .bind(item)
    .execute(pool)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// Whether `payload[key]` is an array that already holds `item`.
///
/// ```
/// use serde_json::json;
///
/// let payload = json!({"mailed": ["a", "b"]});
/// assert!(jobs::checkpoint::holds(&payload, "mailed", "b"));
/// assert!(!jobs::checkpoint::holds(&payload, "mailed", "c"));
/// assert!(!jobs::checkpoint::holds(&payload, "sent", "a"));
/// ```
#[must_use]
pub fn holds(payload: &JsonValue, key: &str, item: &str) -> bool {
    payload
        .get(key)
        .and_then(JsonValue::as_array)
        .is_some_and(|items| items.iter().any(|one| one.as_str() == Some(item)))
}
