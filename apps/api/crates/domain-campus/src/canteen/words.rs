//! How the canteen's log writes a day.

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// `27 October 2026`: a day written out, as it reads on paper whatever the date setting. Text that
/// does not start with a year, a month and a day is nothing.
///
/// ```
/// use domain_campus::canteen::long_date;
///
/// assert_eq!(long_date("2026-10-27"), "27 October 2026");
/// assert_eq!(long_date("2026-01-05"), "5 January 2026");
/// assert_eq!(long_date("nonsense"), "");
/// ```
#[must_use]
pub fn long_date(iso_date: &str) -> String {
    let head: String = iso_date.chars().take(10).collect();
    let mut parts = head.split('-').map(number);
    let (Some(Some(year)), Some(Some(month)), Some(Some(day))) =
        (parts.next(), parts.next(), parts.next())
    else {
        return String::new();
    };
    if year == 0 || month == 0 || day == 0 {
        return String::new();
    }
    let name = usize::try_from(month - 1)
        .ok()
        .and_then(|i| MONTHS.get(i))
        .copied()
        .unwrap_or_default();
    format!("{day} {name} {year}")
}

/// JavaScript's `Number(text)` for the plain digits of a date part.
fn number(text: &str) -> Option<u64> {
    if text.is_empty() {
        return Some(0);
    }
    text.bytes()
        .all(|b| b.is_ascii_digit())
        .then(|| text.parse().ok())
        .flatten()
}
