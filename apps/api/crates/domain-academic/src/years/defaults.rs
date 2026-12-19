//! The year to offer when one is added, by country.

use domain_core::calendar::add_days;

/// The month an academic year usually starts in, by country (1 = January).
const START_MONTH: [(&str, u32); 18] = [
    ("IN", 4),
    ("PK", 4),
    ("BD", 1),
    ("LK", 1),
    ("NP", 4),
    ("US", 8),
    ("CA", 9),
    ("GB", 9),
    ("IE", 9),
    ("FR", 9),
    ("DE", 8),
    ("AE", 9),
    ("SA", 9),
    ("AU", 1),
    ("SG", 1),
    ("MY", 1),
    ("ZA", 1),
    ("NZ", 2),
];

/// A year with its name and dates.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "camelCase")]
pub struct YearSpan {
    /// `2026`, or `2026–27` when it runs across two calendar years.
    pub name: String,
    /// First day, `YYYY-MM-DD`.
    pub start_date: String,
    /// Last day, `YYYY-MM-DD`.
    pub end_date: String,
}

/// The month an academic year starts in for a country; the calendar year for an unknown one.
///
/// ```
/// use domain_academic::years::start_month_of;
///
/// assert_eq!(start_month_of("in"), 4);
/// assert_eq!(start_month_of(" GB "), 9);
/// assert_eq!(start_month_of("ZZ"), 1);
/// ```
#[must_use]
pub fn start_month_of(country_code: &str) -> u32 {
    // JavaScript's `trim` and `toUpperCase`, the way the legacy normalised the code.
    let code = country_code
        .trim_matches(domain_core::text::is_js_space)
        .to_uppercase();
    START_MONTH
        .iter()
        .find(|(known, _)| *known == code)
        .map_or(1, |(_, month)| *month)
}

/// What a year is called: `2026` inside one calendar year, `2026–27` across two.
///
/// ```
/// use domain_academic::years::year_name;
///
/// assert_eq!(year_name("2026-01-01", "2026-12-31"), "2026");
/// assert_eq!(year_name("2026-04-01", "2027-03-31"), "2026\u{2013}27");
/// ```
#[must_use]
pub fn year_name(start_date: &str, end_date: &str) -> String {
    let start: String = start_date.chars().take(4).collect();
    let end: String = end_date.chars().take(4).collect();
    if start == end {
        start
    } else {
        let tail: String = end.chars().skip(2).collect();
        format!("{start}\u{2013}{tail}")
    }
}

/// The year that begins on `start` (`YYYY-MM-DD`) and runs twelve months.
fn year_from(start: &str) -> Option<YearSpan> {
    let year: i64 = start.get(..4)?.parse().ok()?;
    let month: i64 = start.get(5..7)?.parse().ok()?;
    let day: i64 = start.get(8..10)?.parse().ok()?;
    // The same day next year, less one: the 1st gives the last day of the month before. The month
    // is entered on its 1st and the days counted on, so a short month cannot overflow into the next.
    let first = format!("{:04}-{month:02}-01", year + 1);
    let end = add_days(&first, day - 2)?;
    Some(YearSpan {
        name: year_name(start, &end),
        start_date: start.to_owned(),
        end_date: end,
    })
}

/// The usual academic year of a country that `today` (`YYYY-MM-DD`) falls in.
///
/// ```
/// use domain_academic::years::year_containing;
///
/// let y = year_containing("IN", "2026-02-10").unwrap();
/// assert_eq!((y.start_date.as_str(), y.end_date.as_str()), ("2025-04-01", "2026-03-31"));
/// ```
#[must_use]
pub fn year_containing(country_code: &str, today: &str) -> Option<YearSpan> {
    let month = start_month_of(country_code);
    let year_now: i64 = today.get(..4)?.parse().ok()?;
    let month_now: u32 = today.get(5..7)?.parse().ok()?;
    let start_year = if month_now >= month {
        year_now
    } else {
        year_now - 1
    };
    year_from(&format!("{start_year:04}-{month:02}-01"))
}

/// The twelve months that follow a year ending on `end_date`.
///
/// ```
/// use domain_academic::years::year_after;
///
/// let y = year_after("2026-03-31").unwrap();
/// assert_eq!((y.start_date.as_str(), y.end_date.as_str()), ("2026-04-01", "2027-03-31"));
/// ```
#[must_use]
pub fn year_after(end_date: &str) -> Option<YearSpan> {
    year_from(&add_days(end_date, 1)?)
}
