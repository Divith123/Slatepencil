//! The school days an approved leave covers.

use domain_core::calendar::{add_days, is_day, weekday_of};

use super::request_label;

/// A calendar date written `YYYY-MM-DD`. Years outside 2000-2100 are treated as typing slips.
///
/// ```
/// use domain_operations::requests::parse_iso_date;
///
/// assert_eq!(parse_iso_date("2026-11-06"), Some("2026-11-06"));
/// assert_eq!(parse_iso_date("1999-11-06"), None);
/// assert_eq!(parse_iso_date("2026-02-30"), None);
/// ```
#[must_use]
pub fn parse_iso_date(input: &str) -> Option<&str> {
    let b = input.as_bytes();
    let shaped = b.len() == 10
        && b.iter().enumerate().all(|(i, c)| {
            if matches!(i, 4 | 7) {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        });
    let year: i32 = input.get(..4)?.parse().ok()?;
    (shaped && (2000..=2100).contains(&year) && is_day(input)).then_some(input)
}

/// The Saturdays of the month that are holidays, as the setup wizard records them.
fn saturday_holidays(rule: &str) -> &'static [u32] {
    match rule {
        "second" => &[2],
        "first-third" => &[1, 3],
        "second-fourth" => &[2, 4],
        _ => &[],
    }
}

/// The week day id of a day: `mon` to `sun`.
fn week_day_id(day: &str) -> Option<&'static str> {
    const IDS: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
    let sunday_first = usize::try_from(weekday_of(day)?).ok()?;
    IDS.get((sunday_first + 6) % 7).copied()
}

/// Whether the institution is open on a date: the day is in its working week, and it is not one of
/// the Saturdays it takes off. A working week that was never set counts every day as open.
///
/// # Differs from the legacy
///
/// The legacy read the week day of a date through `new Date(...)`, which V8 also accepts for a day
/// that does not exist (`2026-02-30` is 2 March). Only the days of a leave, counted one by one from
/// a real day, ever reach this, so an unreal day is not a working day here.
///
/// ```
/// use domain_operations::requests::is_working_day;
///
/// let week: Vec<String> = ["mon", "tue", "wed", "thu", "fri", "sat"].map(String::from).to_vec();
/// assert!(is_working_day("2026-11-16", &week, "none")); // a Monday
/// assert!(!is_working_day("2026-11-15", &week, "none")); // a Sunday
/// assert!(!is_working_day("2026-11-14", &week, "second")); // the second Saturday
/// ```
#[must_use]
pub fn is_working_day(day: &str, working_week: &[String], saturday_off: &str) -> bool {
    if working_week.is_empty() {
        return true;
    }
    let Some(id) = week_day_id(day) else {
        return false;
    };
    if !working_week.iter().any(|d| d == id) {
        return false;
    }
    if id != "sat" {
        return true;
    }
    let nth = day
        .get(8..10)
        .and_then(|d| d.parse::<u32>().ok())
        .map_or(0, |d| d.div_ceil(7));
    !saturday_holidays(saturday_off).contains(&nth)
}

/// The school days a leave covers: working days that are not a holiday, vacation or closure
/// (`days_off` are the `(start, end)` of those, inclusive).
///
/// ```
/// use domain_operations::requests::school_days;
///
/// let week: Vec<String> = ["mon", "tue", "wed", "thu", "fri"].map(String::from).to_vec();
/// let off = [("2026-11-18".to_owned(), "2026-11-18".to_owned())];
/// let days = school_days("2026-11-16", "2026-11-22", &week, "none", &off);
/// assert_eq!(days, ["2026-11-16", "2026-11-17", "2026-11-19", "2026-11-20"]);
/// ```
#[must_use]
pub fn school_days(
    from: &str,
    to: &str,
    working_week: &[String],
    saturday_off: &str,
    days_off: &[(String, String)],
) -> Vec<String> {
    let mut days = Vec::new();
    let mut day = from.to_owned();
    while day.as_str() <= to {
        let closed = days_off
            .iter()
            .any(|(start, end)| start.as_str() <= day.as_str() && day.as_str() <= end.as_str());
        if !closed && is_working_day(&day, working_week, saturday_off) {
            days.push(day.clone());
        }
        match add_days(&day, 1) {
            Some(next) => day = next,
            None => break,
        }
    }
    days
}

/// The mark an approved leave leaves on a day, so that taking it back removes only its own.
///
/// ```
/// use domain_operations::requests::leave_note;
///
/// assert_eq!(leave_note(7), "Leave REQ-0007");
/// ```
#[must_use]
pub fn leave_note(number: i64) -> String {
    format!("Leave {}", request_label(number))
}
