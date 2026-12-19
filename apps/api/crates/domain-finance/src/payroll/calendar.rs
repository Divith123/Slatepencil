//! The working days of a month, and what one of them is worth.

use domain_core::calendar::{add_days, is_day, weekday_of};

use super::period::{PayPeriod, month_range};

/// The days an institution works, as its workspace records them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PayCalendar {
    /// The week days it opens on (`mon` … `sun`); empty when the setup never said.
    pub working_week: Vec<String>,
    /// The Saturdays it takes off: `none`, `second`, `first-third` or `second-fourth`.
    pub saturday_off: String,
}

/// The week day of a `YYYY-MM-DD` day as the workspace names it, Monday first; `None` when the day
/// is not a real one.
///
/// ```
/// use domain_finance::payroll::week_day_id;
///
/// assert_eq!(week_day_id("2026-01-01"), Some("thu"));
/// assert_eq!(week_day_id("2026-02-31"), None);
/// ```
#[must_use]
pub fn week_day_id(day: &str) -> Option<&'static str> {
    const IDS: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
    let sunday_first = weekday_of(day)?;
    IDS.get(usize::try_from((sunday_first + 6) % 7).ok()?)
        .copied()
}

fn saturdays_off(rule: &str) -> &'static [u32] {
    match rule {
        "second" => &[2],
        "first-third" => &[1, 3],
        "second-fourth" => &[2, 4],
        _ => &[],
    }
}

/// Whether the institution is open on a day: the day is in its working week, and it is not one of
/// the Saturdays it takes off. A working week that was never set counts every day as open.
///
/// ```
/// use domain_finance::payroll::{PayCalendar, is_working_day};
///
/// let week = PayCalendar {
///     working_week: ["mon", "tue", "wed", "thu", "fri", "sat"].map(String::from).to_vec(),
///     saturday_off: "second".into(),
/// };
/// assert!(is_working_day("2026-01-03", &week)); // the first Saturday
/// assert!(!is_working_day("2026-01-10", &week)); // the second one
/// assert!(!is_working_day("2026-01-04", &week)); // a Sunday
/// assert!(is_working_day("2026-01-04", &PayCalendar::default()));
/// ```
#[must_use]
pub fn is_working_day(day: &str, calendar: &PayCalendar) -> bool {
    if calendar.working_week.is_empty() {
        return true;
    }
    let Some(id) = week_day_id(day) else {
        return false;
    };
    if !calendar.working_week.iter().any(|d| d == id) {
        return false;
    }
    if id != "sat" {
        return true;
    }
    let of_month: u32 = day.get(8..10).and_then(|d| d.parse().ok()).unwrap_or(0);
    !saturdays_off(&calendar.saturday_off).contains(&of_month.div_ceil(7))
}

/// The working days inside a stretch, both ends counted. `None` when `from` is not a real day
/// (the legacy raised an error there and answered 500).
///
/// ```
/// use domain_finance::payroll::{PayCalendar, working_days_between};
///
/// let week = PayCalendar {
///     working_week: ["mon", "tue", "wed", "thu", "fri"].map(String::from).to_vec(),
///     saturday_off: "none".into(),
/// };
/// assert_eq!(working_days_between(&week, "2026-01-01", "2026-01-31"), Some(22));
/// assert_eq!(working_days_between(&week, "2026-01-31", "2026-01-01"), Some(0));
/// assert_eq!(working_days_between(&week, "2026-02-30", "2026-03-01"), None);
/// ```
#[must_use]
pub fn working_days_between(calendar: &PayCalendar, from: &str, to: &str) -> Option<i64> {
    if !is_day(from) {
        return None;
    }
    let mut count = 0;
    let mut day = from.to_owned();
    while day.as_str() <= to {
        if is_working_day(&day, calendar) {
            count += 1;
        }
        match add_days(&day, 1) {
            Some(next) => day = next,
            None => break,
        }
    }
    Some(count)
}

/// JavaScript's `Math.round`: halves go up.
fn js_round(value: f64) -> f64 {
    let floor = value.floor();
    if value - floor >= 0.5 {
        floor + 1.0
    } else {
        floor
    }
}

/// What one working day of a month is worth: the basic pay spread over the month's working days,
/// rounded to a minor unit. This is the rate an unpaid day holds back.
///
/// The legacy divides in floating point and rounds half up; so does this.
///
/// ```
/// use domain_finance::payroll::{PayCalendar, PayPeriod, per_diem};
///
/// let week = PayCalendar {
///     working_week: ["mon", "tue", "wed", "thu", "fri"].map(String::from).to_vec(),
///     saturday_off: "none".into(),
/// };
/// let january = PayPeriod::new(2026, 1).unwrap();
/// assert_eq!(per_diem(2_200_000, &week, &january), 100_000);
/// assert_eq!(per_diem(0, &week, &january), 0);
/// ```
#[must_use]
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)] // money is far below 2^53
pub fn per_diem(basic_amount: i64, calendar: &PayCalendar, period: &PayPeriod) -> i64 {
    let (from, to) = month_range(period);
    let days = working_days_between(calendar, &from, &to).unwrap_or(0);
    if days == 0 {
        return 0;
    }
    js_round(basic_amount as f64 / days as f64) as i64
}
