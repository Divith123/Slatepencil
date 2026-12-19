//! Where a charge stands.

use serde::{Deserialize, Serialize};

/// Where a charge stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChargeStatus {
    /// Fully paid.
    Paid,
    /// Partly paid and not yet due.
    Partial,
    /// Untouched and not yet due.
    Unpaid,
    /// Still owed after its due date, even if part of it was paid.
    Overdue,
}

/// Where a charge stands. Anything still owed after its due date is overdue, even if part of it
/// was paid; otherwise it is paid, partly paid or untouched. Dates are `YYYY-MM-DD`, which compare
/// correctly as text. `net` is the amount after any discount.
///
/// ```
/// use domain_finance::fees::{charge_status, ChargeStatus};
///
/// assert_eq!(charge_status(100, 100, "2026-01-01", "2026-06-01"), ChargeStatus::Paid);
/// assert_eq!(charge_status(100, 40, "2026-01-01", "2026-06-01"), ChargeStatus::Overdue);
/// assert_eq!(charge_status(100, 40, "2026-12-01", "2026-06-01"), ChargeStatus::Partial);
/// assert_eq!(charge_status(100, 0, "2026-12-01", "2026-06-01"), ChargeStatus::Unpaid);
/// ```
#[must_use]
pub fn charge_status(net: i64, paid: i64, due_date: &str, today: &str) -> ChargeStatus {
    if paid >= net {
        ChargeStatus::Paid
    } else if due_date < today {
        ChargeStatus::Overdue
    } else if paid > 0 {
        ChargeStatus::Partial
    } else {
        ChargeStatus::Unpaid
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn due_today_is_not_yet_overdue() {
        assert_eq!(
            charge_status(10, 0, "2026-06-01", "2026-06-01"),
            ChargeStatus::Unpaid
        );
    }

    #[test]
    fn a_free_charge_is_paid() {
        assert_eq!(
            charge_status(0, 0, "2020-01-01", "2026-01-01"),
            ChargeStatus::Paid
        );
    }

    #[test]
    fn serialises_lowercase() {
        assert_eq!(
            serde_json::to_string(&ChargeStatus::Overdue).unwrap(),
            "\"overdue\""
        );
    }
}
