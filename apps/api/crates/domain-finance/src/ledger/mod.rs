//! The double-entry ledger: the rules every posted amount obeys.
//!
//! Everything here is a plain function over values: no database, no clock, no randomness. The
//! database half is `persistence::ledger`, which accepts only a [`Journal`] and so only an entry
//! that has already passed [`JournalDraft::validate`].
//!
//! - A [`Journal`] is a set of [`Line`]s that **balance**: in every currency the debits equal the
//!   credits. It has at least [`MIN_LINES`] and at most [`MAX_LINES`] lines, each above zero and
//!   within [`MAX_SAFE_MINOR`].
//! - A posted entry is never edited. A correction is a new entry that [`reverse`]s it: the same
//!   accounts on opposite sides, linked through `reversal_of`.
//! - [`fold`] adds lines up into [`Balances`] in any order; [`trial_balance`] shows whether the
//!   books still agree with themselves.
//! - [`Journal::content_hash`] fingerprints what a caller asked for, so a retry (same key, same
//!   content) is told apart from a key reused for something else.
//! - Money is `i64` minor units of one [`Currency`]. There are no floats and no conversion: an
//!   exchange is two entries, each balanced in its own currency.
//!
//! ```
//! use domain_core::ids::WorkspaceId;
//! use domain_finance::ledger::*;
//!
//! let usd = Currency::parse("USD").unwrap();
//! let cash = AccountId::parse("acct-cash").unwrap();
//! let receivable = AccountId::parse("acct-fees-receivable").unwrap();
//!
//! // A parent pays 1,500.00 against a fee the school had recognised as receivable.
//! let payment = JournalDraft {
//!     id: JournalId::parse("j-0001").unwrap(),
//!     workspace_id: WorkspaceId::new("w-school".to_owned()).unwrap(),
//!     ledger_date: "2026-11-06".to_owned(),
//!     source: Source { kind: "fee.payment".to_owned(), id: "pay-77".to_owned() },
//!     memo: "Receipt R-0042".to_owned(),
//!     actor: "user-bursar".to_owned(),
//!     approval: None,
//!     policy_version: "fees.v1".to_owned(),
//!     idempotency_key: "pay-77-attempt-1".to_owned(),
//!     reversal_of: None,
//!     lines: vec![
//!         Line::debit(cash.clone(), Money::new(150_000, usd.clone())),
//!         Line::credit(receivable.clone(), Money::new(150_000, usd.clone())),
//!     ],
//! }
//! .validate()
//! .unwrap();
//!
//! // A one-sided entry is refused before it gets anywhere near a database.
//! let mut lopsided = payment.clone().into_draft();
//! lopsided.lines[1].amount.minor = 149_999;
//! assert!(matches!(lopsided.validate(), Err(LedgerError::Unbalanced { .. })));
//!
//! // The books agree with themselves after the entry and after its correction.
//! let books = fold(&payment.lines).unwrap();
//! assert_eq!(account_balance(AccountKind::Asset, books.get(&cash, &usd)), 150_000);
//! assert!(trial_balance(&books).is_balanced());
//! ```

mod books;
mod entry;
mod error;
mod primitives;

#[doc(hidden)]
pub mod doc_examples;

pub use books::account::{Account, AccountKind, MAX_CODE, MAX_NAME};
pub use books::balance::{
    Balances, Totals, TrialBalance, TrialRow, account_balance, currency_totals, fold, trial_balance,
};
pub use books::chart::{Chart, Net, Slot, is_reserved_code};
pub use domain_core::{ids::WorkspaceId, money::MAX_SAFE_MINOR};
pub use entry::journal::{
    Journal, JournalDraft, MAX_KIND, MAX_REF, Source, check_balanced, check_ledger_date,
};
pub use entry::line::{Line, Side};
pub use entry::provider::{MAX_EVENT_REF, MAX_PROVIDER, ProviderEvent, ProviderEventDraft};
pub use entry::reversal::{ReversalDraft, reverse};
pub use error::LedgerError;
pub use primitives::ids::{AccountId, JournalId};
pub use primitives::money::{Currency, Money};

/// The fewest lines an entry can have: something is debited and something else credited.
pub const MIN_LINES: usize = 2;
/// The most lines one entry can have. Bounded so a single posting cannot hold a transaction open
/// or a deferred check busy for long; a payroll run posts one entry per group of staff.
pub const MAX_LINES: usize = 200;
/// The longest memo, on an entry or on a line, in characters.
pub const MAX_MEMO: usize = 500;
