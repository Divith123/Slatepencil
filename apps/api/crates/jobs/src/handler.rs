//! What a consumer of the outbox implements.

use std::{future::Future, pin::Pin};

use persistence::outbox::Leased;

/// Why a handler could not finish an event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobError {
    /// Might work later (a receiver is down, a lock was busy): retry with backoff.
    Transient(String),
    /// Can never work (a payload that cannot be read): set the event aside now.
    Permanent(String),
}

/// What a handler returns.
pub type HandleFuture<'a> = Pin<Box<dyn Future<Output = Result<(), JobError>> + Send + 'a>>;

/// Does the work an event announces.
///
/// The same event may reach a handler more than once. Key every effect on `event.id`, so that
/// running it again changes nothing.
pub trait Handler: Send + Sync + 'static {
    /// The topics this handler takes.
    fn topics(&self) -> &'static [&'static str];

    /// Does the work. Nothing here runs inside a database transaction of the worker's; a handler
    /// that writes opens its own, and must not call a remote service while it holds one.
    fn handle<'a>(&'a self, event: &'a Leased) -> HandleFuture<'a>;
}
