//! Which dates are school days.

use domain_core::calendar::weekday_of;

/// Which Saturdays of the month an institution takes off, by the rule it keeps.
fn saturdays_off(rule: &str) -> &'static [i64] {
    match rule {
        "second" => &[2],
        "first-third" => &[1, 3],
        "second-fourth" => &[2, 4],
        _ => &[],
    }
}

/// Whether the institution is open on a date: the day is in its working week, and it is not one of
/// the Saturdays it takes off. A working week that was never set counts every day as open, so a
/// warning is never raised on a guess. `date` must be a real `YYYY-MM-DD` day.
///
/// ```
/// use domain_academic::attendance::is_working_day;
///
/// let week = ["mon", "tue", "wed", "thu", "fri", "sat"];
/// assert!(is_working_day("2026-11-06", &week, "none")); // Friday
/// assert!(!is_working_day("2026-11-08", &week, "none")); // Sunday
/// assert!(!is_working_day("2026-11-14", &week, "second")); // second Saturday
/// assert!(is_working_day("2026-11-07", &week, "second")); // first Saturday
/// assert!(is_working_day("2026-11-08", &[], "none"));
/// ```
#[must_use]
pub fn is_working_day(date: &str, working_week: &[&str], saturday_off: &str) -> bool {
    if working_week.is_empty() {
        return true;
    }
    let Some(sunday_first) = weekday_of(date) else {
        return false;
    };
    let id = match sunday_first {
        0 => "sun",
        1 => "mon",
        2 => "tue",
        3 => "wed",
        4 => "thu",
        5 => "fri",
        _ => "sat",
    };
    if !working_week.contains(&id) {
        return false;
    }
    if id != "sat" {
        return true;
    }
    let day_of_month: i64 = date.get(8..10).and_then(|d| d.parse().ok()).unwrap_or(0);
    let nth = (day_of_month + 6) / 7;
    !saturdays_off(saturday_off).contains(&nth)
}
