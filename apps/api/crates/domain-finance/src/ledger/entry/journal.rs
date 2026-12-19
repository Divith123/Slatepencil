//! The journal entry: a set of lines that balance, with the facts that explain it.

use std::ops::Deref;

use domain_core::idempotency::IdempotencyKey;
use domain_core::{calendar::is_day, ids::WorkspaceId};

use crate::ledger::{
    JournalId, LedgerError, Line, MAX_LINES, MAX_MEMO, MIN_LINES, currency_totals, primitives::text,
};

/// The longest actor, approval reference or source id.
pub const MAX_REF: usize = 128;
/// The longest policy version or source kind.
pub const MAX_KIND: usize = 64;

/// The business document an entry came from: a fee payment, a payroll run, a refund.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    /// What kind of document, as a dotted name (`fee.payment`).
    pub kind: String,
    /// Which one.
    pub id: String,
}

/// An entry as a caller describes it, not yet checked. [`JournalDraft::validate`] turns it into a
/// [`Journal`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JournalDraft {
    /// The new entry's id. Chosen by the caller; a retry may use another, the first one wins.
    pub id: JournalId,
    /// The institution. Must be the workspace of the session that posts it.
    pub workspace_id: WorkspaceId,
    /// The day the entry belongs to in the books, `YYYY-MM-DD`.
    pub ledger_date: String,
    /// The document it records.
    pub source: Source,
    /// What happened, in words for the person reading the books. May be empty.
    pub memo: String,
    /// Who caused it: a user id, or `system` for a job.
    pub actor: String,
    /// The reference of the approval that allowed it, when the workflow needs one.
    pub approval: Option<String>,
    /// The version of the rules that produced the amounts (`fees.v1`).
    pub policy_version: String,
    /// The caller's key for this one attempt (8 to 64 of `A-Z a-z 0-9 . _ : -`).
    pub idempotency_key: String,
    /// The entry this one reverses, if it is a correction.
    pub reversal_of: Option<JournalId>,
    /// The lines, in the order they are stored.
    pub lines: Vec<Line>,
}

/// An entry that has passed every rule: two to [`MAX_LINES`] lines, each above zero and within
/// the safe amount, balanced in every currency, with well-formed text and key.
///
/// The only way to get one is [`JournalDraft::validate`] (or [`reverse`](crate::ledger::reverse), which
/// ends in it), and nothing can change it afterwards: it derefs to the draft for reading only.
/// That is what lets the database layer accept a `&Journal` without checking it again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Journal(JournalDraft);

impl Deref for Journal {
    type Target = JournalDraft;

    fn deref(&self) -> &JournalDraft {
        &self.0
    }
}

impl Journal {
    /// Gives the draft back, to build a changed copy that must be validated again.
    ///
    /// ```
    /// # use domain_finance::ledger::doc_examples::sample_draft;
    /// let journal = sample_draft().validate().unwrap();
    /// let mut draft = journal.into_draft();
    /// draft.lines.pop();
    /// assert!(draft.validate().is_err());
    /// ```
    #[must_use]
    pub fn into_draft(self) -> JournalDraft {
        self.0
    }
}

/// Whether some lines can be an entry: [`MIN_LINES`] to [`MAX_LINES`] of them, each above zero and
/// within [`MAX_SAFE_MINOR`](crate::ledger::MAX_SAFE_MINOR), and in every currency the debits equal the
/// credits.
///
/// ```
/// use domain_finance::ledger::{check_balanced, AccountId, Currency, LedgerError, Line, Money};
///
/// let usd = Currency::parse("USD").unwrap();
/// let cash = AccountId::parse("cash").unwrap();
/// let fees = AccountId::parse("fees").unwrap();
/// let line = |debit: bool, minor| {
///     let (account, amount) = (if debit { cash.clone() } else { fees.clone() }, Money::new(minor, usd.clone()));
///     if debit { Line::debit(account, amount) } else { Line::credit(account, amount) }
/// };
/// assert!(check_balanced(&[line(true, 500), line(false, 500)]).is_ok());
/// assert!(matches!(
///     check_balanced(&[line(true, 500), line(false, 499)]),
///     Err(LedgerError::Unbalanced { debit: 500, credit: 499, .. })
/// ));
/// assert_eq!(check_balanced(&[line(true, 500)]), Err(LedgerError::TooFewLines { count: 1 }));
/// ```
///
/// # Errors
///
/// The first rule broken: the number of lines, a line's amount, the balance of a currency, or an
/// overflow.
pub fn check_balanced(lines: &[Line]) -> Result<(), LedgerError> {
    if lines.len() < MIN_LINES {
        return Err(LedgerError::TooFewLines { count: lines.len() });
    }
    if lines.len() > MAX_LINES {
        return Err(LedgerError::TooManyLines { count: lines.len() });
    }
    for (currency, totals) in currency_totals(lines)? {
        if totals.debit != totals.credit {
            return Err(LedgerError::Unbalanced {
                currency,
                debit: totals.debit,
                credit: totals.credit,
            });
        }
    }
    Ok(())
}

/// Whether `date` is a real day written `YYYY-MM-DD`: the form the ledger date and every `as of`
/// date of a report must have.
///
/// ```
/// use domain_finance::ledger::{check_ledger_date, LedgerError};
///
/// assert!(check_ledger_date("2028-02-29").is_ok());
/// assert_eq!(check_ledger_date("2026-02-29"), Err(LedgerError::BadDate));
/// assert_eq!(check_ledger_date("06/11/2026"), Err(LedgerError::BadDate));
/// ```
///
/// # Errors
///
/// [`LedgerError::BadDate`].
pub fn check_ledger_date(date: &str) -> Result<(), LedgerError> {
    if is_day(date) {
        Ok(())
    } else {
        Err(LedgerError::BadDate)
    }
}

impl JournalDraft {
    /// Applies every rule of the ledger.
    ///
    /// ```
    /// # use domain_finance::ledger::doc_examples::sample_draft;
    /// use domain_finance::ledger::LedgerError;
    ///
    /// let journal = sample_draft().validate().unwrap();
    /// assert_eq!(journal.lines.len(), 2);
    ///
    /// let mut late = sample_draft();
    /// late.ledger_date = "2026-02-30".to_owned();
    /// assert_eq!(late.validate().unwrap_err(), LedgerError::BadDate);
    ///
    /// let mut short_key = sample_draft();
    /// short_key.idempotency_key = "abc".to_owned();
    /// assert_eq!(short_key.validate().unwrap_err(), LedgerError::BadKey);
    /// ```
    ///
    /// # Errors
    ///
    /// The first [`LedgerError`] found.
    pub fn validate(self) -> Result<Journal, LedgerError> {
        text::token("actor", &self.actor, MAX_REF)?;
        if let Some(approval) = &self.approval {
            text::token("approval", approval, MAX_REF)?;
        }
        text::token("policy version", &self.policy_version, MAX_KIND)?;
        text::token("source kind", &self.source.kind, MAX_KIND)?;
        text::token("source id", &self.source.id, MAX_REF)?;
        text::note("memo", &self.memo, MAX_MEMO)?;
        check_ledger_date(&self.ledger_date)?;
        IdempotencyKey::parse(&self.idempotency_key).map_err(|_| LedgerError::BadKey)?;
        if self.reversal_of.as_ref() == Some(&self.id) {
            return Err(LedgerError::SelfReversal);
        }
        check_balanced(&self.lines)?;
        Ok(Journal(self))
    }
}
