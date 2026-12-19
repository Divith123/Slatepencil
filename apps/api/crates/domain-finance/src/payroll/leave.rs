//! What a year of leave leaves.

/// What is left of a grant: granted minus taken, never below zero.
///
/// ```
/// use domain_finance::payroll::days_left;
///
/// assert_eq!(days_left(12, 5), 7);
/// assert_eq!(days_left(2, 5), 0);
/// ```
#[must_use]
pub fn days_left(granted: i64, taken: i64) -> i64 {
    (granted - taken).max(0)
}

/// The sentence for an approval the granted days cannot carry; `None` when they can, or when the
/// kind of leave grants no days at all (unlimited).
///
/// ```
/// use domain_finance::payroll::over_balance;
///
/// assert_eq!(
///     over_balance(10, 3, 12).as_deref(),
///     Some("That leave would take 13 days of the 12 granted this year.")
/// );
/// assert_eq!(over_balance(10, 2, 12), None);
/// assert_eq!(over_balance(100, 5, 0), None);
/// ```
#[must_use]
pub fn over_balance(taken: i64, days: i64, granted: i64) -> Option<String> {
    (granted > 0 && taken + days > granted).then(|| {
        format!(
            "That leave would take {} days of the {granted} granted this year.",
            taken + days
        )
    })
}
