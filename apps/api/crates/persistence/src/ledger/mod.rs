//! The finance ledger on PostgreSQL: immutable, balanced double entry, posted inside the caller's
//! transaction.
//!
//! The pure rules are `domain_finance::ledger`; this module is the other half. It accepts only a
//! validated [`Journal`](domain_finance::ledger::Journal) and the database enforces the same rules
//! again, for every writer, in `migrations/0003_ledger.sql`:
//!
//! - an entry has 2 to 200 lines and balances in every currency, checked by a deferred constraint
//!   trigger at **commit**;
//! - posted entries, lines and provider events cannot be updated, deleted or truncated; a
//!   correction is a new entry that mirrors the original ([`reverse`](domain_finance::ledger::reverse)),
//!   at most once;
//! - lines can only be added in the transaction that inserts their entry;
//! - a line's workspace, entry and account belong together, and its currency is its account's;
//! - an idempotency key is used once per workspace, for ever.
//!
//! ## Calling it
//!
//! Every function takes the connection of a [`TenantTx`](crate::tenant::TenantTx) and runs on it. The
//! caller owns the transaction: [`post`] writes the entry and its `ledger.posted` outbox row and
//! leaves the commit to the caller, so a fee payment, its activity entry and its journal commit
//! together. Nothing here calls anything outside the database.
//!
//! ```text
//! let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
//! // ... the module's own rows ...
//! let posted = ledger::post(tx.conn(), &journal).await?;   // last: it holds the ledger lock
//! tx.commit().await?;                                       // the balance check runs here
//! ```
//!
//! Posting takes a per-workspace lock that lasts until the caller commits, so postings of one
//! workspace are numbered without gaps and a retry meets its original instead of racing it. To keep
//! the lock short and to rule out deadlocks, lock and write the module's own rows first and post
//! **last**, in the same order everywhere. A caller that has to read the books to decide what to
//! post (the difference between a document and what the books hold for it) calls
//! [`lock_for_posting`] first and reads afterwards.
//!
//! | Integration | Call | Source | Key |
//! |---|---|---|---|
//! | Fee payment | `post` | `fee.payment` / receipt id | the request's `Idempotency-Key` |
//! | Receipt void or refund | `journal`, `reversed_by`, `reverse`, `post` | the original's source | a new key |
//! | Payroll run | `post` (one entry per group of staff) | `payroll.run` / run id | `payroll-<run>-<group>` |
//! | Canteen top-up from a gateway | `post_provider_event` | `canteen.topup` / order id | derived from the event |
//! | Month-end report | `trial_balance(.., Some("2026-10-31"))` | | |
//!
//! ## Errors
//!
//! [`PostError::KeyReused`] is a 409 with code `idempotency-key-reused`, as the fee payments answer;
//! [`PostError::ProviderEventChanged`] is a 409 `provider-event-changed`. A commit that fails with
//! SQLSTATE `23514` means the database refused an entry that does not balance: a bug, since a
//! validated entry always does. See [`PostError::conflict_code`].

pub mod accounts;
mod error;
mod lock;
mod post;
mod provider;
mod read;

pub use error::PostError;
pub use lock::lock_for_posting;
pub use post::{POSTED_TOPIC, post};
pub use provider::post_provider_event;
pub use read::{StoredJournal, balances, journal, reversed_by, trial_balance};

/// What posting did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Posted {
    /// The entry the key stands for: the one just written, or on a replay the first one.
    pub journal_id: String,
    /// Its posting number in its workspace (1, 2, 3 ... without gaps).
    pub seq: i64,
    /// `true` when nothing new was written because this was a retry of an earlier posting. The
    /// API answers a replay with 200 and `Idempotent-Replay: true`, a first posting with 201.
    pub replayed: bool,
}
