//! The month of attendance a parent reads.

use domain_core::calendar::add_days;

/// A month written `YYYY-MM`, or `None` when the text is not one (years outside 2000-2100 are
/// typing slips).
///
/// ```
/// use domain_institution::portal::parse_month;
///
/// assert_eq!(parse_month("2026-10"), Some("2026-10"));
/// assert_eq!(parse_month("2026-13"), None);
/// assert_eq!(parse_month("1999-12"), None);
/// assert_eq!(parse_month("2026-10-01"), None);
/// ```
#[must_use]
pub fn parse_month(input: &str) -> Option<&str> {
    let bytes = input.as_bytes();
    let shaped = bytes.len() == 7
        && bytes.iter().enumerate().all(|(i, b)| {
            if i == 4 {
                *b == b'-'
            } else {
                b.is_ascii_digit()
            }
        });
    if !shaped {
        return None;
    }
    let year: u32 = input.get(..4)?.parse().ok()?;
    let month: u32 = input.get(5..)?.parse().ok()?;
    ((2000..=2100).contains(&year) && (1..=12).contains(&month)).then_some(input)
}

/// The first and last day of a `YYYY-MM` month, as `YYYY-MM-DD`; `None` for text that is not a
/// month.
///
/// ```
/// use domain_institution::portal::month_bounds;
///
/// assert_eq!(month_bounds("2026-10"), Some(("2026-10-01".to_owned(), "2026-10-31".to_owned())));
/// assert_eq!(month_bounds("2024-02").map(|m| m.1), Some("2024-02-29".to_owned()));
/// assert_eq!(month_bounds("2100-02").map(|m| m.1), Some("2100-02-28".to_owned()));
/// ```
#[must_use]
pub fn month_bounds(month: &str) -> Option<(String, String)> {
    let first = format!("{month}-01");
    // The 32nd day of the month is the first of the next; one day before it is the last.
    let next = add_days(&first, 31).and_then(|late| {
        let year: i32 = late.get(..4)?.parse().ok()?;
        let number: u32 = late.get(5..7)?.parse().ok()?;
        Some(format!("{year:04}-{number:02}-01"))
    })?;
    let last = add_days(&next, -1)?;
    Some((first, last))
}
