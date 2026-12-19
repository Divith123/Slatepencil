//! Corrections. A posted entry is never edited; to undo it, post another entry that mirrors it.

use crate::ledger::{Journal, JournalDraft, JournalId, LedgerError};

/// What a caller supplies for the correcting entry. The workspace, source and lines come from the
/// entry being reversed; everything about *this* posting (when, by whom, under which key) is new.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReversalDraft {
    /// The correcting entry's id.
    pub id: JournalId,
    /// The day the correction belongs to in the books, `YYYY-MM-DD`.
    pub ledger_date: String,
    /// The caller's key for this attempt.
    pub idempotency_key: String,
    /// Who is correcting.
    pub actor: String,
    /// The approval that allowed the correction, when the workflow needs one.
    pub approval: Option<String>,
    /// The version of the rules that decided to reverse.
    pub policy_version: String,
    /// Why, in words for the person reading the books.
    pub memo: String,
}

/// Builds the entry that cancels `original`: the same accounts and amounts on the opposite sides,
/// linked to the original through `reversal_of`. Nothing about `original` changes.
///
/// The result is validated like any entry, so it balances whenever the original did, and posting it
/// takes every account back to where it stood before the original.
///
/// ```
/// # use domain_finance::ledger::doc_examples::{sample_draft, reversal_draft};
/// use domain_finance::ledger::{fold, reverse, Side};
///
/// let original = sample_draft().validate().unwrap();
/// let undo = reverse(&original, reversal_draft()).unwrap();
///
/// assert_eq!(undo.reversal_of.as_ref(), Some(&original.id));
/// assert_eq!(undo.lines[0].side, Side::Credit); // the original debited cash
/// let both: Vec<_> = original.lines.iter().chain(undo.lines.iter()).collect();
/// assert!(fold(both).unwrap().iter().all(|(_, _, t)| t.net_debit() == 0));
///
/// // A correction is not corrected again: post a fresh entry instead.
/// assert!(reverse(&undo, reversal_draft()).is_err());
/// ```
///
/// # Errors
///
/// [`LedgerError::ReversalOfReversal`] when `original` is itself a correction,
/// [`LedgerError::SelfReversal`] when the new id is the original's, or any rule of
/// [`JournalDraft::validate`] the new text breaks.
pub fn reverse(original: &Journal, with: ReversalDraft) -> Result<Journal, LedgerError> {
    if original.reversal_of.is_some() {
        return Err(LedgerError::ReversalOfReversal);
    }
    let lines = original
        .lines
        .iter()
        .map(|line| {
            let mut mirrored = line.clone();
            mirrored.side = line.side.opposite();
            mirrored
        })
        .collect();
    JournalDraft {
        id: with.id,
        workspace_id: original.workspace_id.clone(),
        ledger_date: with.ledger_date,
        source: original.source.clone(),
        memo: with.memo,
        actor: with.actor,
        approval: with.approval,
        policy_version: with.policy_version,
        idempotency_key: with.idempotency_key,
        reversal_of: Some(original.id.clone()),
        lines,
    }
    .validate()
}
