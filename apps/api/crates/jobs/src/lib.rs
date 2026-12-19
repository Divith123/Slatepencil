//! Durable background work.
//!
//! A business change writes its announcement to the outbox in the same transaction
//! (`persistence::outbox::enqueue`). A [`Worker`] leases those rows, runs the [`Handler`] for the
//! row's topic outside any transaction, and then acknowledges, retries or sets the row aside.
//!
//! What the worker guarantees, and what it leaves to handlers:
//!
//! - **At least once.** A row whose worker dies is taken over when its lease lapses, so a handler
//!   can run twice for one event and must be idempotent (key its effects on `Leased::id`).
//! - **Fencing.** Every lease has a fence; only the holder of the newest one may acknowledge, so a
//!   worker that stalled past its lease cannot overwrite the work of the one that took over. A
//!   worker that notices it lost the lease stops the handler.
//! - **Heartbeat.** While a handler runs, the lease is renewed, so a slow handler is not mistaken
//!   for a dead worker.
//! - **Fairness.** No workspace gets more than its share of a batch.
//! - **Bounded work.** At most [`Settings::concurrency`] handlers run at once, a handler that panics
//!   is a transient failure, and a row that keeps failing is set aside after
//!   [`Settings::max_attempts`] for an operator.
//! - **Clean shutdown.** On the shutdown signal no new rows are leased; in-flight handlers get
//!   [`Settings::grace`] to finish, and the leases of those that do not are handed back.
//!
//! Two more pieces live beside the worker. [`checkpoint`] lets a handler write on the event it
//! holds (who it has already served, a secret it has used up), fenced like an acknowledgement.
//! [`schedule`] runs periodic maintenance tasks, each under a PostgreSQL advisory lock so two
//! instances never run one at once, in bounded batches, with a dry-run mode.

#![forbid(unsafe_code)]

pub mod checkpoint;
mod handler;
pub mod schedule;
mod worker;

pub use handler::{HandleFuture, Handler, JobError};
pub use persistence::outbox::Leased;
pub use worker::{Settings, Stats, Worker};
