//! Watching the ledger without touching it.

use std::sync::Arc;

use jobs::{HandleFuture, Handler, Leased};
use persistence::ledger::POSTED_TOPIC;

use crate::consumers::Deps;

/// Counts the journals that were posted. A posting is final and has already been made inside the
/// transaction that announced it, so there is nothing for a worker to do but be able to say how
/// many there were; the event holds ids and amounts and none of it reaches a log or a label.
pub struct LedgerWatch(Arc<Deps>);

impl LedgerWatch {
    /// A consumer sharing `deps`.
    #[must_use]
    pub const fn new(deps: Arc<Deps>) -> Self {
        Self(deps)
    }
}

impl Handler for LedgerWatch {
    fn topics(&self) -> &'static [&'static str] {
        &[POSTED_TOPIC]
    }

    fn handle<'a>(&'a self, _: &'a Leased) -> HandleFuture<'a> {
        self.0.metrics.journal_posted();
        Box::pin(std::future::ready(Ok(())))
    }
}
