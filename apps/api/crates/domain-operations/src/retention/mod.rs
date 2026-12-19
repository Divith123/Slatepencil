//! How long background data is kept, and how much one maintenance run may remove.
//!
//! These are the numbers the `maintenance` service reads. Rules that already exist elsewhere are
//! not repeated: a webhook delivery is kept [`webhooks::retry::DELIVERY_KEEP_DAYS`], and a form's
//! answers carry their own `expires_at`, set from the form's retention when they were given.
//!
//! [`webhooks::retry::DELIVERY_KEEP_DAYS`]: crate::webhooks::retry::DELIVERY_KEEP_DAYS

/// The days an idempotency key is remembered. The column default of `idempotency_key.expires_at`
/// says the same; a key past it may be reused for a new operation.
pub const IDEMPOTENCY_KEEP_DAYS: i32 = 30;

/// The days a delivered outbox row is kept after it was delivered, for looking into an incident.
pub const OUTBOX_DELIVERED_KEEP_DAYS: i32 = 14;

/// The days an outbox row set aside for an operator is kept before it is forgotten.
pub const OUTBOX_DEAD_KEEP_DAYS: i32 = 90;

/// The days after which a token is removed from an outbox row that still holds one, whatever
/// became of the row. An invitation lasts seven days, so a token older than that opens nothing and
/// need not be kept.
pub const SECRET_KEEP_DAYS: i32 = 7;

/// The topics whose events carry a token.
pub const SECRET_TOPICS: [&str; 2] = ["invitation.issued", "invitation.sent"];

/// The payload keys that hold a token: the plain one and the one sealed under the server secret.
pub const SECRET_KEYS: [&str; 2] = ["token", "sealedToken"];

/// Rows removed by one statement unless the operator asks otherwise.
pub const DEFAULT_BATCH: i64 = 1_000;

/// The most rows one statement may remove.
pub const MAX_BATCH: i64 = 10_000;

/// The most statements one run of one task makes, so a backlog is worked off over several runs
/// instead of holding a lock and a connection for as long as it takes.
pub const MAX_BATCHES_PER_RUN: u32 = 50;

/// The batch size to use for a requested one: at least 1, at most [`MAX_BATCH`].
///
/// ```
/// use domain_operations::retention::{clamp_batch, MAX_BATCH};
///
/// assert_eq!(clamp_batch(0), 1);
/// assert_eq!(clamp_batch(250), 250);
/// assert_eq!(clamp_batch(i64::MAX), MAX_BATCH);
/// ```
#[must_use]
pub fn clamp_batch(requested: i64) -> i64 {
    requested.clamp(1, MAX_BATCH)
}

#[cfg(test)]
mod tests {
    use super::*;

    const _: () = assert!(OUTBOX_DEAD_KEEP_DAYS > OUTBOX_DELIVERED_KEEP_DAYS);
    const _: () = assert!(SECRET_KEEP_DAYS < OUTBOX_DELIVERED_KEEP_DAYS);

    #[test]
    fn a_batch_is_never_smaller_than_one() {
        assert_eq!(clamp_batch(-5), 1);
    }
}
