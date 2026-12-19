//! How a library lends.

mod book;
mod lending;

pub use book::{BOOK_CATEGORIES, BookFields, BookInput, copies_available, settle_book};
pub use lending::{fine_charge_name, holding_limit, late_fine, loan_status, renewal_refused};

use domain_core::money::currency_exponent;

/// What an institution lends by. Money is whole minor units, as everywhere else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LibraryRules {
    /// Days a book may stay out before it is due back.
    pub loan_days: i32,
    /// What each day past the due date costs.
    pub fine_per_day: i64,
    /// Books one person may hold at once.
    pub max_loans: i32,
    /// How many times a loan may be extended.
    pub max_renewals: i32,
}

/// Where a type of institution starts: a late day costs one whole unit of its currency; a
/// pre-school or primary school lends one book for a week; a university lends several for a month.
/// These are starting points the librarian can change, not policy.
///
/// ```
/// use domain_campus::library::default_rules;
///
/// assert_eq!(default_rules("university", "", "USD").loan_days, 28);
/// assert_eq!(default_rules("school", "primary", "USD").max_loans, 1);
/// assert_eq!(default_rules("college", "", "JPY").fine_per_day, 1);
/// assert_eq!(default_rules("college", "", "USD").fine_per_day, 100);
/// ```
#[must_use]
pub fn default_rules(
    kind_of_institution: &str,
    institution_kind: &str,
    currency: &str,
) -> LibraryRules {
    let fine = 10_i64.pow(currency_exponent(currency));
    let (loan_days, max_loans, max_renewals) =
        if matches!(institution_kind, "preschool" | "primary") {
            (7, 1, 1)
        } else {
            match kind_of_institution {
                "university" => (28, 5, 2),
                "college" => (14, 3, 2),
                "training" => (7, 2, 1),
                _ => (14, 2, 1),
            }
        };
    LibraryRules {
        loan_days,
        fine_per_day: fine,
        max_loans,
        max_renewals,
    }
}
