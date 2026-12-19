//! The money events a journal is derived from, and how each becomes a balanced entry.

use domain_core::money::receipt_label;
use serde::{Deserialize, Serialize};

use super::entry::{Account, EntryKind, JournalEntry, JournalLine, Side, compare_entries};

/// A charge as the journal needs it. The discount posts beside the charge, not hidden inside it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChargeEvent {
    /// The charge.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// Before the discount.
    pub amount: i64,
    /// The concession given.
    pub discount: i64,
    /// The day it falls due, which is the day it bills.
    pub due_date: String,
}

/// A receipt as the journal needs it. A voided payment never reaches the journal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentEvent {
    /// The payment.
    pub id: String,
    /// The number on the receipt.
    pub receipt_number: i64,
    /// Minor units.
    pub amount: i64,
    /// How it was paid.
    pub method: String,
    /// `YYYY-MM-DD`.
    pub paid_on: String,
}

/// An approved refund as the journal needs it. Pending and rejected ones post nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RefundEvent {
    /// The refund.
    pub id: String,
    /// Minor units.
    pub amount: i64,
    /// The day it was approved, which is the day the money went out.
    pub decided_on: String,
    /// How the original receipt was paid, so the money leaves the account it came in through.
    pub method: String,
    /// The receipt the refund takes from.
    pub receipt_number: i64,
}

/// A posted pay run as the journal needs it. Nothing before posting posts anything.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PayRunEvent {
    /// The run.
    pub id: String,
    /// The pay month's year.
    pub year: i64,
    /// The pay month, 1 to 12.
    pub month: i64,
    /// Total gross.
    pub gross: i64,
    /// Total deductions.
    pub deductions: i64,
    /// Total net.
    pub net: i64,
    /// The day the run was posted, in the institution's time zone.
    pub posted_on: String,
}

/// Which account money received lands in, by how it was paid. Cash and anything unclassified sit in
/// the cash box; a cheque counts as bank money once it is banked.
///
/// ```
/// use domain_finance::accounting::{account_for_method, Account};
///
/// assert_eq!(account_for_method("cash"), Account::Cash);
/// assert_eq!(account_for_method("other"), Account::Cash);
/// assert_eq!(account_for_method("cheque"), Account::Bank);
/// ```
#[must_use]
pub fn account_for_method(method: &str) -> Account {
    if matches!(method, "cash" | "other") {
        Account::Cash
    } else {
        Account::Bank
    }
}

fn line(account: Account, side: Side, amount: i64, memo: &str) -> JournalLine {
    JournalLine {
        account,
        side,
        amount,
        memo: memo.to_owned(),
    }
}

/// A bill raised: the student owes the net, the concession given is its own line, revenue is gross.
///
/// ```
/// use domain_finance::accounting::{charge_entry, entry_balanced, ChargeEvent};
///
/// let entry = charge_entry(&ChargeEvent {
///     id: "c".into(), name: "Tuition".into(), amount: 1000, discount: 100, due_date: "2026-04-01".into(),
/// });
/// assert_eq!(entry.lines.len(), 3);
/// assert!(entry_balanced(&entry));
/// ```
#[must_use]
pub fn charge_entry(charge: &ChargeEvent) -> JournalEntry {
    let mut lines = vec![line(
        Account::Receivable,
        Side::Debit,
        charge.amount - charge.discount,
        &charge.name,
    )];
    if charge.discount > 0 {
        lines.push(line(
            Account::Discounts,
            Side::Debit,
            charge.discount,
            &charge.name,
        ));
    }
    lines.push(line(
        Account::Revenue,
        Side::Credit,
        charge.amount,
        &charge.name,
    ));
    JournalEntry {
        date: charge.due_date.clone(),
        kind: EntryKind::Charge,
        source_id: charge.id.clone(),
        label: format!("Charge {}", charge.name),
        lines,
    }
}

/// Money received: the cash box or the bank takes it, the student's debt lets it go.
#[must_use]
pub fn payment_entry(payment: &PaymentEvent) -> JournalEntry {
    let label = format!("Receipt {}", receipt_label(payment.receipt_number));
    JournalEntry {
        date: payment.paid_on.clone(),
        kind: EntryKind::Payment,
        source_id: payment.id.clone(),
        lines: vec![
            line(
                account_for_method(&payment.method),
                Side::Debit,
                payment.amount,
                &label,
            ),
            line(Account::Receivable, Side::Credit, payment.amount, &label),
        ],
        label,
    }
}

/// Money sent back: the refund account takes it, the account it came in through lets it go.
#[must_use]
pub fn refund_entry(refund: &RefundEvent) -> JournalEntry {
    let label = format!("Refund of {}", receipt_label(refund.receipt_number));
    JournalEntry {
        date: refund.decided_on.clone(),
        kind: EntryKind::Refund,
        source_id: refund.id.clone(),
        lines: vec![
            line(Account::Refunds, Side::Debit, refund.amount, &label),
            line(
                account_for_method(&refund.method),
                Side::Credit,
                refund.amount,
                &label,
            ),
        ],
        label,
    }
}

/// One posted pay run: the month's salaries become an expense, what was withheld waits to be paid
/// over, and the net left through the bank. No name and no salary of one person appears here.
#[must_use]
pub fn payroll_entry(run: &PayRunEvent) -> JournalEntry {
    let label = format!("Pay run {}-{:02}", run.year, run.month);
    let mut lines = vec![line(Account::Salaries, Side::Debit, run.gross, &label)];
    if run.deductions > 0 {
        lines.push(line(
            Account::Withheld,
            Side::Credit,
            run.deductions,
            &label,
        ));
    }
    lines.push(line(Account::Bank, Side::Credit, run.net, &label));
    JournalEntry {
        date: run.posted_on.clone(),
        kind: EntryKind::Payroll,
        source_id: run.id.clone(),
        label,
        lines,
    }
}

/// The money events a journal is derived from.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Events {
    /// Bills raised.
    pub charges: Vec<ChargeEvent>,
    /// Receipts that count.
    pub payments: Vec<PaymentEvent>,
    /// Refunds approved.
    pub refunds: Vec<RefundEvent>,
    /// Pay runs posted.
    pub runs: Vec<PayRunEvent>,
}

/// The journal of a period: every bill, receipt and approved refund, and every month of pay that
/// went out, as balanced entries in the order the books read. Bills and receipts are expected to be
/// the ones of the period already (the ledger query selects them by day); refunds and pay runs are
/// kept when their day falls inside `period`, which is `None` for everything ever recorded.
///
/// ```
/// use domain_finance::accounting::{journal, Events, PaymentEvent};
///
/// let events = Events {
///     payments: vec![PaymentEvent {
///         id: "p".into(), receipt_number: 7, amount: 500, method: "cash".into(), paid_on: "2026-05-01".into(),
///     }],
///     ..Events::default()
/// };
/// assert_eq!(journal(&events, None)[0].label, "Receipt R-0007");
/// ```
#[must_use]
pub fn journal(events: &Events, period: Option<(&str, &str)>) -> Vec<JournalEntry> {
    let within = |day: &str| period.is_none_or(|(from, to)| day >= from && day <= to);
    let mut entries: Vec<JournalEntry> = events
        .charges
        .iter()
        .map(charge_entry)
        .chain(events.payments.iter().map(payment_entry))
        .chain(
            events
                .refunds
                .iter()
                .filter(|r| within(&r.decided_on))
                .map(refund_entry),
        )
        .chain(
            events
                .runs
                .iter()
                .filter(|r| within(&r.posted_on))
                .map(payroll_entry),
        )
        .collect();
    entries.sort_by(compare_entries);
    entries
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounting::entry_balanced;

    #[test]
    fn every_derived_entry_balances() {
        let charge = charge_entry(&ChargeEvent {
            id: "c".into(),
            name: "Tuition".into(),
            amount: 1_000,
            discount: 0,
            due_date: "2026-04-01".into(),
        });
        assert_eq!(charge.lines.len(), 2);
        let pay = payroll_entry(&PayRunEvent {
            id: "r".into(),
            year: 2026,
            month: 3,
            gross: 900,
            deductions: 100,
            net: 800,
            posted_on: "2026-03-31".into(),
        });
        assert_eq!(pay.label, "Pay run 2026-03");
        for entry in [
            charge,
            pay,
            refund_entry(&RefundEvent {
                id: "f".into(),
                amount: 5,
                decided_on: "2026-01-01".into(),
                method: "card".into(),
                receipt_number: 3,
            }),
        ] {
            assert!(entry_balanced(&entry), "{entry:?}");
        }
    }
}
