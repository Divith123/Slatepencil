//! The maintenance process: periodic, bounded clean-up, one runner at a time.
//!
//! Each task forgets one kind of row that has outlived its use, in small batches, under a
//! PostgreSQL advisory lock named after the task (see [`jobs::schedule`]). However many copies of
//! this process run, one runs a given task at a time; a copy that finds the lock taken skips that
//! run. A run touches at most `batch x max_batches` rows and leaves the rest for the next, so a
//! backlog never holds a lock or a connection for long. With `SLATEPENCIL_MAINTENANCE_DRY_RUN=true`
//! every task counts what it would remove and removes nothing.
//!
//! | Task | Forgets | Legacy job |
//! |---|---|---|
//! | `idempotency-keys` | keys past their `expires_at` (30 days after use) | none (new) |
//! | `outbox-delivered` | events delivered more than 14 days ago | none (new) |
//! | `outbox-dead` | events set aside more than 90 days ago | none (new) |
//! | `outbox-secrets` | invitation tokens still held by an event older than 7 days | none (new) |
//! | `webhook-deliveries` | webhook deliveries older than their keeping period | `DeliveryDispatcher.purge` |
//! | `form-answers` | form answers past their retention | `FormRetentionJob` |
//!
//! Legacy timers that are not tasks here: `DeliveryDispatcher.run` (sending, the worker's
//! `deliver`), `ConnectionKeeper` (kept a single Node connection and a Redis connection warm; the
//! `sqlx` pool checks a connection before it hands it out and there is no Redis), and
//! `EscalationService` (see the migration report: its logic is private to the API crate).

#![forbid(unsafe_code)]

pub mod config;
pub mod metrics;
pub mod tasks;
