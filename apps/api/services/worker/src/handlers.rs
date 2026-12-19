//! Turning an announced event into webhook deliveries. Every other topic has its own consumer in
//! [`crate::consumers`].

use integration::webhooks::fan_out;
use jobs::{HandleFuture, Handler, JobError, Leased};
use sqlx::PgPool;

/// The events a webhook can subscribe to (`EVENT_TYPES` in `@repo/shared/integrations`).
pub const WEBHOOK_TOPICS: [&str; 5] = [
    "student.created",
    "student.updated",
    "student.deleted",
    "payment.recorded",
    "notice.published",
];

/// Turns an event into one delivery per subscribed endpoint.
pub struct FanOut {
    pool: PgPool,
}

impl FanOut {
    /// A handler writing to `pool`.
    #[must_use]
    pub const fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl Handler for FanOut {
    fn topics(&self) -> &'static [&'static str] {
        &WEBHOOK_TOPICS
    }

    fn handle<'a>(&'a self, event: &'a Leased) -> HandleFuture<'a> {
        Box::pin(async move {
            fan_out(&self.pool, event)
                .await
                .map(|_| ())
                .map_err(|error| JobError::Transient(error.to_string()))
        })
    }
}
