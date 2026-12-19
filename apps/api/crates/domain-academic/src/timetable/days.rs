//! The days of the week lessons are held, and dates read as school days.

use domain_core::calendar::weekday_of;

/// The seven days as the timetable names them, Monday first.
pub const WEEK_DAY_IDS: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];

/// The days lessons can be held: the working week, Monday first. A week that was never set means
/// Monday to Friday.
///
/// ```
/// use domain_academic::timetable::teaching_days;
///
/// assert_eq!(teaching_days(&["sat", "wed", "mon"]), ["mon", "wed", "sat"]);
/// assert_eq!(teaching_days(&[]), ["mon", "tue", "wed", "thu", "fri"]);
/// ```
#[must_use]
pub fn teaching_days(working_week: &[&str]) -> Vec<&'static str> {
    let days: Vec<&'static str> = WEEK_DAY_IDS
        .iter()
        .copied()
        .filter(|day| working_week.contains(day))
        .collect();
    if days.is_empty() {
        WEEK_DAY_IDS.iter().copied().take(5).collect()
    } else {
        days
    }
}

/// A day id (`mon` … `sun`) exactly as written; anything else is not a day.
///
/// ```
/// use domain_academic::timetable::parse_day;
///
/// assert_eq!(parse_day("sun"), Some("sun"));
/// assert_eq!(parse_day("Monday"), None);
/// ```
#[must_use]
pub fn parse_day(input: &str) -> Option<&'static str> {
    WEEK_DAY_IDS.iter().copied().find(|day| *day == input)
}

/// Where a day falls in the week, Monday first; `None` for what is not a day (the legacy answered
/// -1, which sorts before Monday as `None` does).
///
/// ```
/// use domain_academic::timetable::day_index;
///
/// assert_eq!(day_index("mon"), Some(0));
/// assert_eq!(day_index("sun"), Some(6));
/// assert_eq!(day_index("x"), None);
/// ```
#[must_use]
pub fn day_index(day: &str) -> Option<usize> {
    WEEK_DAY_IDS.iter().position(|d| *d == day)
}

/// A calendar date written `YYYY-MM-DD` that is a real day in the years 2000 to 2100; years outside
/// them are treated as typing slips. The text comes back as it was written.
///
/// ```
/// use domain_academic::timetable::parse_iso_date;
///
/// assert_eq!(parse_iso_date("2026-11-06"), Some("2026-11-06"));
/// assert_eq!(parse_iso_date("2026-02-30"), None);
/// assert_eq!(parse_iso_date("1999-12-31"), None);
/// assert_eq!(parse_iso_date("2026-1-06"), None);
/// ```
#[must_use]
pub fn parse_iso_date(input: &str) -> Option<&str> {
    let bytes = input.as_bytes();
    let shaped = bytes.len() == 10
        && bytes.iter().enumerate().all(|(i, b)| {
            if matches!(i, 4 | 7) {
                *b == b'-'
            } else {
                b.is_ascii_digit()
            }
        });
    if !shaped {
        return None;
    }
    let year: u32 = input.get(..4)?.parse().ok()?;
    ((2000..=2100).contains(&year) && domain_core::calendar::is_day(input)).then_some(input)
}

/// The weekday id of a `YYYY-MM-DD` date; `None` when it is not a real day.
///
/// ```
/// use domain_academic::timetable::week_day_of;
///
/// assert_eq!(week_day_of("2026-11-06"), Some("fri"));
/// assert_eq!(week_day_of("2026-11-08"), Some("sun"));
/// ```
#[must_use]
pub fn week_day_of(date: &str) -> Option<&'static str> {
    let sunday_first = usize::try_from(weekday_of(date)?).ok()?;
    WEEK_DAY_IDS.get((sunday_first + 6) % 7).copied()
}
