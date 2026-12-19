//! When a permission or a pass holds.

use serde::{Deserialize, Serialize};

use super::{
    day::is_day,
    week::{ALL_WEEKDAYS, on_weekdays, weekdays_label},
};

/// The moment a rule is asked about, at the institution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Moment {
    /// `YYYY-MM-DD`.
    pub day: String,
    /// `HH:MM`.
    pub time: String,
}

impl Moment {
    /// A moment from its day and time.
    #[must_use]
    pub fn new(day: &str, time: &str) -> Self {
        Self {
            day: day.to_owned(),
            time: time.to_owned(),
        }
    }
}

/// When a permission or a pass holds. A field left empty does not limit: no `valid_from` means
/// since always, no `weekdays` means every day, no `from_time` means from the start of the day.
/// The times are a half-open span: `from_time` is in, `until_time` is out, so "until 15:00" is
/// not yet 15:00.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeWindow {
    /// First day it holds, `YYYY-MM-DD`.
    pub valid_from: Option<String>,
    /// Last day it holds.
    pub valid_until: Option<String>,
    /// A weekday mask (bit 0 is Sunday).
    pub weekdays: Option<i64>,
    /// Earliest time of day, `HH:MM`.
    pub from_time: Option<String>,
    /// First time of day it no longer holds.
    pub until_time: Option<String>,
}

/// Whether text is a clock time `HH:MM`, 00:00 to 23:59.
///
/// ```
/// use domain_core::calendar::is_clock;
///
/// assert!(is_clock("00:00") && is_clock("23:59"));
/// assert!(!is_clock("24:00") && !is_clock("9:30") && !is_clock("12:60"));
/// ```
#[must_use]
pub fn is_clock(value: &str) -> bool {
    let b = value.as_bytes();
    matches!(b, [h1 @ (b'0' | b'1'), h2, b':', m1 @ b'0'..=b'5', m2]
        if h1.is_ascii_digit() && h2.is_ascii_digit() && m2.is_ascii_digit())
        || matches!(b, [b'2', b'0'..=b'3', b':', b'0'..=b'5', m2] if m2.is_ascii_digit())
}

/// Whether a window covers a moment.
///
/// ```
/// use domain_core::calendar::{covers_moment, Moment, TimeWindow};
///
/// let until_three = TimeWindow { until_time: Some("15:00".into()), ..TimeWindow::default() };
/// assert!(covers_moment(&until_three, &Moment::new("2026-11-06", "14:59")));
/// assert!(!covers_moment(&until_three, &Moment::new("2026-11-06", "15:00")));
/// ```
#[must_use]
pub fn covers_moment(window: &TimeWindow, now: &Moment) -> bool {
    window
        .valid_from
        .as_deref()
        .is_none_or(|from| now.day.as_str() >= from)
        && window
            .valid_until
            .as_deref()
            .is_none_or(|until| now.day.as_str() <= until)
        && on_weekdays(window.weekdays, &now.day)
        && window
            .from_time
            .as_deref()
            .is_none_or(|from| now.time.as_str() >= from)
        && window
            .until_time
            .as_deref()
            .is_none_or(|until| now.time.as_str() < until)
}

/// What a window says in a line: `Mon to Fri, 14:00 to 15:30, until 30 Nov 2026`. Empty when it
/// limits nothing. `format_day` writes a `YYYY-MM-DD` day the way the institution reads dates.
///
/// ```
/// use domain_core::calendar::{describe_window, TimeWindow};
///
/// let window = TimeWindow { weekdays: Some(0b0111110), from_time: Some("14:00".into()), until_time: Some("15:30".into()), ..TimeWindow::default() };
/// assert_eq!(describe_window(&window, |d| d.to_owned()), "Mon to Fri, 14:00 to 15:30");
/// ```
#[must_use]
pub fn describe_window(window: &TimeWindow, format_day: impl Fn(&str) -> String) -> String {
    let mut parts: Vec<String> = Vec::new();
    if window.weekdays.is_some_and(|m| m != ALL_WEEKDAYS) {
        parts.push(weekdays_label(window.weekdays));
    }
    match (&window.from_time, &window.until_time) {
        (Some(from), Some(until)) => parts.push(format!("{from} to {until}")),
        (Some(from), None) => parts.push(format!("from {from}")),
        (None, Some(until)) => parts.push(format!("until {until}")),
        (None, None) => {}
    }
    match (&window.valid_from, &window.valid_until) {
        (Some(from), Some(until)) => {
            parts.push(format!("{} to {}", format_day(from), format_day(until)));
        }
        (Some(from), None) => parts.push(format!("from {}", format_day(from))),
        (None, Some(until)) => parts.push(format!("until {}", format_day(until))),
        (None, None) => {}
    }
    parts.join(", ")
}

/// Everything wrong with a window, one sentence each; empty when it can be saved.
///
/// ```
/// use domain_core::calendar::{window_problems, TimeWindow};
///
/// assert!(window_problems(&TimeWindow::default()).is_empty());
/// let bad = TimeWindow { from_time: Some("15:00".into()), until_time: Some("14:00".into()), ..TimeWindow::default() };
/// assert_eq!(window_problems(&bad), ["The end time must be after the start time."]);
/// ```
#[must_use]
pub fn window_problems(window: &TimeWindow) -> Vec<&'static str> {
    let mut problems = Vec::new();
    let valid_day = |d: &Option<String>| d.as_deref().is_some_and(is_day);
    let valid_clock = |t: &Option<String>| t.as_deref().is_some_and(is_clock);
    if window.valid_from.is_some() && !valid_day(&window.valid_from) {
        problems.push("Choose a real first day.");
    }
    if window.valid_until.is_some() && !valid_day(&window.valid_until) {
        problems.push("Choose a real last day.");
    }
    if let (Some(from), Some(until)) = (&window.valid_from, &window.valid_until)
        && valid_day(&window.valid_from)
        && valid_day(&window.valid_until)
        && until < from
    {
        problems.push("The last day cannot be before the first day.");
    }
    if window
        .weekdays
        .is_some_and(|w| !(1..=ALL_WEEKDAYS).contains(&w))
    {
        problems.push("Choose at least one day of the week.");
    }
    if window.from_time.is_some() && !valid_clock(&window.from_time) {
        problems.push("Use a time like 14:00.");
    }
    if window.until_time.is_some() && !valid_clock(&window.until_time) {
        problems.push("Use a time like 15:30.");
    }
    if let (Some(from), Some(until)) = (&window.from_time, &window.until_time)
        && valid_clock(&window.from_time)
        && valid_clock(&window.until_time)
        && until <= from
    {
        problems.push("The end time must be after the start time.");
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moment_is_built_from_its_parts_and_a_window_round_trips_as_camel_case() {
        let moment = Moment::new("2026-11-06", "09:30");
        assert_eq!(
            (moment.day.as_str(), moment.time.as_str()),
            ("2026-11-06", "09:30")
        );
        let window = TimeWindow {
            valid_from: Some("2026-01-01".into()),
            from_time: Some("08:00".into()),
            ..TimeWindow::default()
        };
        let json = serde_json::to_value(&window).unwrap();
        assert_eq!(json["validFrom"], "2026-01-01");
        assert_eq!(json["fromTime"], "08:00");
        assert_eq!(serde_json::from_value::<TimeWindow>(json).unwrap(), window);
    }

    #[test]
    fn every_problem_a_window_can_have_is_named() {
        let window = TimeWindow {
            valid_from: Some("2026-13-01".into()),
            valid_until: Some("nope".into()),
            weekdays: Some(0),
            from_time: Some("25:00".into()),
            until_time: Some("9:00".into()),
        };
        assert_eq!(
            window_problems(&window),
            [
                "Choose a real first day.",
                "Choose a real last day.",
                "Choose at least one day of the week.",
                "Use a time like 14:00.",
                "Use a time like 15:30.",
            ]
        );
    }
}
