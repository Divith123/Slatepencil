//! The shape of a journal: accounts, sides, lines, entries, and the order entries read in.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

/// The accounts the fee ledger maps onto: a fixed starter chart, so every institution's journal
/// reads the same way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Account {
    /// Cash on hand.
    Cash,
    /// The bank account.
    Bank,
    /// What students owe.
    Receivable,
    /// Fee revenue.
    Revenue,
    /// Discounts and concessions.
    Discounts,
    /// Refunds paid.
    Refunds,
    /// Salaries and wages.
    Salaries,
    /// Deductions payable.
    Withheld,
}

impl Account {
    /// The name the journal shows.
    ///
    /// ```
    /// use domain_finance::accounting::Account;
    ///
    /// assert_eq!(Account::Receivable.label(), "Fees receivable");
    /// ```
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Cash => "Cash on hand",
            Self::Bank => "Bank account",
            Self::Receivable => "Fees receivable",
            Self::Revenue => "Fee revenue",
            Self::Discounts => "Discounts & concessions",
            Self::Refunds => "Refunds paid",
            Self::Salaries => "Salaries & wages",
            Self::Withheld => "Deductions payable",
        }
    }
}

/// Which side of the books a line sits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    /// Debit.
    Debit,
    /// Credit.
    Credit,
}

/// One debit or credit of a journal entry. Amounts are whole minor units and always positive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalLine {
    /// The account.
    pub account: Account,
    /// Debit or credit.
    pub side: Side,
    /// Minor units.
    pub amount: i64,
    /// What it is for.
    pub memo: String,
}

/// What produced an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryKind {
    /// A bill raised.
    Charge,
    /// Money received.
    Payment,
    /// Money sent back.
    Refund,
    /// Pay posted.
    Payroll,
}

/// One balanced journal entry derived from a money event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalEntry {
    /// The day the money event happened, in the institution's time zone: `YYYY-MM-DD`.
    pub date: String,
    /// What produced it.
    pub kind: EntryKind,
    /// The fee row it came from, for tracing the entry back to its receipt or bill.
    pub source_id: String,
    /// What the entry is called in the journal, such as `Receipt R-0007`.
    pub label: String,
    /// Its lines.
    pub lines: Vec<JournalLine>,
}

/// How much a side of an entry or a whole journal adds up to, in minor units.
#[must_use]
pub fn side_total(lines: &[JournalLine], side: Side) -> i64 {
    lines
        .iter()
        .filter(|l| l.side == side)
        .map(|l| l.amount)
        .sum()
}

/// Whether an entry's debits equal its credits. A derived entry that is not balanced is a bug.
#[must_use]
pub fn entry_balanced(entry: &JournalEntry) -> bool {
    side_total(&entry.lines, Side::Debit) == side_total(&entry.lines, Side::Credit)
}

/// The order a journal reads in: by day, and within a day bills first, receipts next, refunds after
/// them and posted pay last, so the same ledger always tells the same story.
#[must_use]
pub fn compare_entries(a: &JournalEntry, b: &JournalEntry) -> Ordering {
    let rank = |kind: EntryKind| match kind {
        EntryKind::Charge => 0,
        EntryKind::Payment => 1,
        EntryKind::Refund => 2,
        EntryKind::Payroll => 3,
    };
    a.date
        .cmp(&b.date)
        .then_with(|| rank(a.kind).cmp(&rank(b.kind)))
        .then_with(|| a.source_id.cmp(&b.source_id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_reads_bills_then_receipts_then_refunds_then_pay() {
        let day = "2026-02-02";
        let at = |kind, id: &str| JournalEntry {
            date: day.into(),
            kind,
            source_id: id.into(),
            label: String::new(),
            lines: vec![],
        };
        let mut entries = [
            at(EntryKind::Payroll, "a"),
            at(EntryKind::Refund, "a"),
            at(EntryKind::Payment, "b"),
            at(EntryKind::Payment, "a"),
            at(EntryKind::Charge, "z"),
        ];
        entries.sort_by(compare_entries);
        let order: Vec<_> = entries
            .iter()
            .map(|e| (e.kind, e.source_id.as_str()))
            .collect();
        assert_eq!(
            order,
            [
                (EntryKind::Charge, "z"),
                (EntryKind::Payment, "a"),
                (EntryKind::Payment, "b"),
                (EntryKind::Refund, "a"),
                (EntryKind::Payroll, "a"),
            ]
        );
    }
}
