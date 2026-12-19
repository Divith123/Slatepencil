//! Fixtures the doc-tests share. Not part of the API: hidden from the docs, subject to change.

use domain_core::ids::WorkspaceId;

use super::{AccountId, Currency, JournalDraft, JournalId, Line, Money, ReversalDraft, Source};

/// A balanced two-line draft: 1,500.00 USD into cash from fees receivable.
///
/// # Panics
///
/// Never: every literal below is well-formed. It is a fixture for doc-tests, which may unwrap.
#[must_use]
#[allow(clippy::unwrap_used, clippy::missing_panics_doc)]
pub fn sample_draft() -> JournalDraft {
    let usd = Currency::parse("USD").unwrap();
    JournalDraft {
        id: JournalId::parse("j-0001").unwrap(),
        workspace_id: WorkspaceId::new("w-school".to_owned()).unwrap(),
        ledger_date: "2026-11-06".to_owned(),
        source: Source {
            kind: "fee.payment".to_owned(),
            id: "pay-77".to_owned(),
        },
        memo: "Receipt R-0042".to_owned(),
        actor: "user-bursar".to_owned(),
        approval: None,
        policy_version: "fees.v1".to_owned(),
        idempotency_key: "pay-77-attempt-1".to_owned(),
        reversal_of: None,
        lines: vec![
            Line::debit(
                AccountId::parse("acct-cash").unwrap(),
                Money::new(150_000, usd.clone()),
            ),
            Line::credit(
                AccountId::parse("acct-fees-receivable").unwrap(),
                Money::new(150_000, usd),
            ),
        ],
    }
}

/// The details of a correction of [`sample_draft`].
///
/// # Panics
///
/// Never; see [`sample_draft`].
#[must_use]
#[allow(clippy::unwrap_used, clippy::missing_panics_doc)]
pub fn reversal_draft() -> ReversalDraft {
    ReversalDraft {
        id: JournalId::parse("j-0002").unwrap(),
        ledger_date: "2026-11-07".to_owned(),
        idempotency_key: "pay-77-void-1".to_owned(),
        actor: "user-bursar".to_owned(),
        approval: Some("approval-9".to_owned()),
        policy_version: "fees.v1".to_owned(),
        memo: "Receipt R-0042 voided".to_owned(),
    }
}
