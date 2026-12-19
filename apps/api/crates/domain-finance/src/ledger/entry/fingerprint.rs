//! What makes two postings "the same request": the fingerprint a retry must reproduce.

use domain_core::idempotency::payload_hash;
use serde_json::{Value, json};

use crate::ledger::Journal;

impl Journal {
    /// The fingerprint of the entry's content, as the hex SHA-256 of its canonical JSON
    /// ([`payload_hash`]).
    ///
    /// It covers everything the caller decided: the ledger date, source, memo, actor, approval,
    /// policy version, the entry it reverses, and every line in order. It leaves out the entry's
    /// own id and the idempotency key, because a retry may choose another id and the key is what
    /// the fingerprint is stored *under*. The institution is left out too: keys are per institution.
    ///
    /// So the same attempt sent twice has the same fingerprint, and a key reused for a different
    /// entry has a different one. Line order counts, because it is the order the lines are stored.
    ///
    /// ```
    /// # use domain_finance::ledger::doc_examples::sample_draft;
    /// use domain_finance::ledger::JournalId;
    ///
    /// let first = sample_draft().validate().unwrap();
    ///
    /// let mut retry = sample_draft();
    /// retry.id = JournalId::parse("j-retry-0002").unwrap();
    /// assert_eq!(retry.validate().unwrap().content_hash(), first.content_hash());
    ///
    /// let mut changed = sample_draft();
    /// changed.lines[0].amount.minor += 1;
    /// changed.lines[1].amount.minor += 1;
    /// assert_ne!(changed.validate().unwrap().content_hash(), first.content_hash());
    /// ```
    #[must_use]
    pub fn content_hash(&self) -> String {
        payload_hash(&self.fingerprint())
    }

    fn fingerprint(&self) -> Value {
        let lines: Vec<Value> = self
            .lines
            .iter()
            .map(|line| {
                json!({
                    "account": line.account.as_str(),
                    "side": line.side.as_str(),
                    "minor": line.amount.minor,
                    "currency": line.amount.currency.as_str(),
                    "memo": line.memo,
                })
            })
            .collect();
        json!({
            "v": 1,
            "ledgerDate": self.ledger_date,
            "source": { "kind": self.source.kind, "id": self.source.id },
            "memo": self.memo,
            "actor": self.actor,
            "approval": self.approval,
            "policyVersion": self.policy_version,
            "reversalOf": self.reversal_of.as_ref().map(crate::ledger::JournalId::as_str),
            "lines": lines,
        })
    }
}
