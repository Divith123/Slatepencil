//! A copy with a person: whether it is late, what being late costs, and how far a loan stretches.

use domain_core::calendar::days_between;

use super::LibraryRules;

/// Where a loan stands on `today`: `returned` once back, `overdue` past its due day, else `issued`.
///
/// ```
/// use domain_campus::library::loan_status;
///
/// assert_eq!(loan_status(None, "2026-11-07", "2026-11-07"), "issued");
/// assert_eq!(loan_status(None, "2026-11-06", "2026-11-07"), "overdue");
/// assert_eq!(loan_status(Some("2026-11-01"), "2026-10-01", "2026-11-07"), "returned");
/// ```
#[must_use]
pub fn loan_status(returned_on: Option<&str>, due_on: &str, today: &str) -> &'static str {
    if returned_on.is_some() {
        "returned"
    } else if today > due_on {
        "overdue"
    } else {
        "issued"
    }
}

/// The fine for a copy that comes back on `today`: each day past `due_on` costs `fine_per_day`.
///
/// ```
/// use domain_campus::library::late_fine;
///
/// assert_eq!(late_fine("2026-11-01", "2026-11-04", 100), 300);
/// assert_eq!(late_fine("2026-11-04", "2026-11-01", 100), 0);
/// assert_eq!(late_fine("2026-11-04", "2026-11-04", 100), 0);
/// ```
#[must_use]
pub fn late_fine(due_on: &str, today: &str, fine_per_day: i64) -> i64 {
    days_between(due_on, today)
        .unwrap_or(0)
        .max(0)
        .saturating_mul(fine_per_day)
}

/// Why a person may not take another book: they hold the most the library lends at once.
///
/// ```
/// use domain_campus::library::holding_limit;
///
/// assert_eq!(holding_limit(1), "They already hold 1 book, the most this library lends at once.");
/// assert_eq!(holding_limit(3), "They already hold 3 books, the most this library lends at once.");
/// ```
#[must_use]
pub fn holding_limit(max_loans: i32) -> String {
    let books = if max_loans == 1 { "book" } else { "books" };
    format!("They already hold {max_loans} {books}, the most this library lends at once.")
}

/// Why a loan that is out and on time cannot be renewed, if it cannot.
///
/// ```
/// use domain_campus::library::{LibraryRules, renewal_refused};
///
/// let rules = LibraryRules { loan_days: 14, fine_per_day: 100, max_loans: 2, max_renewals: 1 };
/// assert_eq!(renewal_refused(&rules, 0), None);
/// assert_eq!(renewal_refused(&rules, 1).as_deref(), Some("It has been renewed 1 time already."));
/// let none = LibraryRules { max_renewals: 0, ..rules };
/// assert_eq!(renewal_refused(&none, 0).as_deref(), Some("This library does not renew loans."));
/// ```
#[must_use]
pub fn renewal_refused(rules: &LibraryRules, renewals: i32) -> Option<String> {
    if renewals < rules.max_renewals {
        return None;
    }
    Some(if rules.max_renewals == 0 {
        "This library does not renew loans.".to_owned()
    } else {
        let times = if rules.max_renewals == 1 {
            "time"
        } else {
            "times"
        };
        format!(
            "It has been renewed {} {times} already.",
            rules.max_renewals
        )
    })
}

/// The name of the fee charge a student's late fine becomes, cut to 120 UTF-16 units as the legacy
/// cut it.
///
/// ```
/// use domain_campus::library::fine_charge_name;
///
/// assert_eq!(fine_charge_name("Gitanjali"), "Library fine: Gitanjali");
/// assert_eq!(fine_charge_name(&"x".repeat(200)).len(), 120);
/// ```
#[must_use]
pub fn fine_charge_name(title: &str) -> String {
    domain_core::text::cut_utf16(&format!("Library fine: {title}"), 120)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fine_counts_whole_days_across_months_and_years() {
        assert_eq!(late_fine("2026-12-30", "2027-01-02", 50), 150);
        assert_eq!(late_fine("2028-02-28", "2028-03-01", 1), 2);
        assert_eq!(late_fine("not a day", "2028-03-01", 1), 0);
    }

    #[test]
    fn several_renewals_are_counted_in_the_plural() {
        let rules = LibraryRules {
            loan_days: 7,
            fine_per_day: 1,
            max_loans: 1,
            max_renewals: 3,
        };
        assert_eq!(renewal_refused(&rules, 2), None);
        assert_eq!(
            renewal_refused(&rules, 3).as_deref(),
            Some("It has been renewed 3 times already.")
        );
    }
}
