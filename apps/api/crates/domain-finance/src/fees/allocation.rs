//! Splitting one payment across the charges a student owes.

use serde::{Deserialize, Serialize};

/// A charge that can still take payment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Payable {
    /// The charge.
    pub id: String,
    /// What the receipt line says.
    pub name: String,
    /// `YYYY-MM-DD`.
    pub due_date: String,
    /// What is still owed, in minor units.
    pub balance: i64,
}

/// How much of a payment went to one charge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AllocatedLine {
    /// The charge.
    pub charge_id: String,
    /// The charge's name.
    pub description: String,
    /// Minor units taken against it.
    pub amount: i64,
}

/// Splits a payment across charges, the one due soonest first, so the oldest dues clear before
/// newer ones. Charges with the same date keep the order they came in. The caller guarantees the
/// amount does not exceed what is owed, so nothing is left over; if it does, the excess is simply
/// not allocated.
///
/// ```
/// use domain_finance::fees::{allocate, Payable};
///
/// let charge = |id: &str, due: &str, balance| Payable { id: id.into(), name: id.into(), due_date: due.into(), balance };
/// let lines = allocate(150, &[charge("later", "2026-12-01", 100), charge("sooner", "2026-11-01", 100)]);
/// assert_eq!(lines.iter().map(|l| (l.charge_id.as_str(), l.amount)).collect::<Vec<_>>(), [("sooner", 100), ("later", 50)]);
/// ```
#[must_use]
pub fn allocate(amount: i64, payables: &[Payable]) -> Vec<AllocatedLine> {
    let mut ordered: Vec<&Payable> = payables.iter().filter(|p| p.balance > 0).collect();
    ordered.sort_by(|a, b| a.due_date.cmp(&b.due_date));

    let mut lines = Vec::new();
    let mut remaining = amount;
    for payable in ordered {
        if remaining <= 0 {
            break;
        }
        let take = remaining.min(payable.balance);
        lines.push(AllocatedLine {
            charge_id: payable.id.clone(),
            description: payable.name.clone(),
            amount: take,
        });
        remaining -= take;
    }
    lines
}

/// What is owed across a set of charges; a negative balance counts as nothing owed.
///
/// ```
/// use domain_finance::fees::{total_balance, Payable};
///
/// let charge = |balance| Payable { id: "c".into(), name: "c".into(), due_date: "2026-11-01".into(), balance };
/// assert_eq!(total_balance(&[charge(100), charge(-30), charge(5)]), 105);
/// ```
#[must_use]
pub fn total_balance(payables: &[Payable]) -> i64 {
    payables
        .iter()
        .fold(0_i64, |sum, p| sum.saturating_add(p.balance.max(0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none() -> Vec<AllocatedLine> {
        Vec::new()
    }

    fn charge(id: &str, due: &str, balance: i64) -> Payable {
        Payable {
            id: id.into(),
            name: format!("{id} fee"),
            due_date: due.into(),
            balance,
        }
    }

    #[test]
    fn oldest_due_date_is_cleared_first_and_ties_keep_their_order() {
        let payables = [
            charge("b", "2026-02-01", 50),
            charge("a", "2026-01-01", 50),
            charge("c", "2026-02-01", 50),
        ];
        let lines = allocate(120, &payables);
        let taken: Vec<_> = lines
            .iter()
            .map(|l| (l.charge_id.as_str(), l.amount))
            .collect();
        assert_eq!(taken, [("a", 50), ("b", 50), ("c", 20)]);
        assert_eq!(lines[0].description, "a fee");
    }

    #[test]
    fn paid_up_and_overpaid_charges_take_nothing() {
        let payables = [
            charge("zero", "2026-01-01", 0),
            charge("credit", "2026-01-01", -10),
            charge("open", "2026-03-01", 10),
        ];
        assert_eq!(allocate(100, &payables).len(), 1);
    }

    #[test]
    fn a_zero_or_negative_payment_allocates_nothing() {
        assert_eq!(allocate(0, &[charge("a", "2026-01-01", 10)]), none());
        assert_eq!(allocate(-5, &[charge("a", "2026-01-01", 10)]), none());
        assert_eq!(allocate(5, &[]), none());
    }

    #[test]
    fn total_ignores_negative_balances_and_cannot_overflow() {
        assert_eq!(
            total_balance(&[charge("a", "x", i64::MAX), charge("b", "x", 5)]),
            i64::MAX
        );
        assert_eq!(total_balance(&[]), 0);
    }
}
