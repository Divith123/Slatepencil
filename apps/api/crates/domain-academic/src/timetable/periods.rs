//! A period of the school day as a person sets it: its name, its times and whether it is a break.

use domain_core::text::clean_text;

use super::{DayPlan, GeneratedPeriod, parse_time, plan_day, to_minutes};

/// The longest a period's name may be.
pub const PERIOD_NAME_MAX: usize = 40;

/// What a body said about a yes-or-no field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Sent {
    /// Not mentioned.
    #[default]
    Missing,
    /// Sent as `null`.
    Null,
    /// Sent as this.
    Flag(bool),
}

/// What a request said about a period; a field it does not mention stays as it is.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PeriodInput {
    /// The name as typed (`null` counts as empty).
    pub name: Option<String>,
    /// The start as typed (`null` counts as a time that cannot be read).
    pub start_time: Option<String>,
    /// The end as typed.
    pub end_time: Option<String>,
    /// Whether it is a break.
    pub is_break: Sent,
}

/// A period as it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeriodFields {
    /// `HH:MM`.
    pub start_time: String,
    /// `HH:MM`.
    pub end_time: String,
}

/// The fields a request changes, checked.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PeriodChanges {
    /// The new name, cleaned.
    pub name: Option<String>,
    /// The new start, padded.
    pub start_time: Option<String>,
    /// The new end, padded.
    pub end_time: Option<String>,
    /// Whether it is now a break.
    pub is_break: Option<bool>,
}

impl PeriodChanges {
    /// Whether the request changes nothing.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.name.is_none()
            && self.start_time.is_none()
            && self.end_time.is_none()
            && self.is_break.is_none()
    }
}

/// Checks what a request says about a period against the period as it stands (`None` when it is
/// being made).
///
/// # Errors
///
/// The sentence for the first thing wrong: name, then the times, then the break, then the order of
/// the two times.
///
/// ```
/// use domain_academic::timetable::{PeriodInput, settle_period};
///
/// let input = PeriodInput { name: Some("  Period   1 ".into()), start_time: Some("8:30".into()), end_time: Some("09:10".into()), ..PeriodInput::default() };
/// let changes = settle_period(None, &input).unwrap();
/// assert_eq!(changes.name.as_deref(), Some("Period 1"));
/// assert_eq!(changes.start_time.as_deref(), Some("08:30"));
/// let backwards = PeriodInput { start_time: Some("10:00".into()), end_time: Some("09:00".into()), ..PeriodInput::default() };
/// assert_eq!(settle_period(None, &backwards), Err("{A period} must end after it starts."));
/// ```
pub fn settle_period(
    current: Option<&PeriodFields>,
    input: &PeriodInput,
) -> Result<PeriodChanges, &'static str> {
    let mut changes = PeriodChanges::default();
    if let Some(typed) = &input.name {
        let name = clean_text(typed, PERIOD_NAME_MAX);
        if name.is_empty() {
            return Err("Give the {period} a name.");
        }
        changes.name = Some(name);
    }
    let time = |typed: &Option<String>| -> Result<Option<String>, &'static str> {
        typed.as_deref().map_or(Ok(None), |text| {
            parse_time(text)
                .map(Some)
                .ok_or("Enter times as hours and minutes, like 08:30.")
        })
    };
    changes.start_time = time(&input.start_time)?;
    changes.end_time = time(&input.end_time)?;
    match input.is_break {
        Sent::Missing => {}
        Sent::Null => return Err("Say whether this is a break."),
        Sent::Flag(flag) => changes.is_break = Some(flag),
    }
    let start = changes
        .start_time
        .as_deref()
        .or_else(|| current.map(|c| c.start_time.as_str()));
    let end = changes
        .end_time
        .as_deref()
        .or_else(|| current.map(|c| c.end_time.as_str()));
    if let (Some(start), Some(end)) = (start, end)
        && to_minutes(start) >= to_minutes(end)
    {
        return Err("{A period} must end after it starts.");
    }
    Ok(changes)
}

/// `Number.isInteger`: the whole number a value is, when it is one.
#[allow(clippy::cast_possible_truncation)] // the bounds the callers check are small
fn whole(number: f64) -> Option<i64> {
    (number.is_finite() && number.fract() == 0.0 && number.abs() < 9e15).then_some(number as i64)
}

/// Checks a request to lay out a whole day and lays it out. Numbers arrive as JavaScript read them
/// (`NaN` for what is not a number).
///
/// # Errors
///
/// The sentence for the first thing wrong, in the order the legacy checked: the start, the length
/// of a lesson, how many lessons, where the break comes and how long it lasts, then whether the
/// day fits before midnight.
///
/// ```
/// use domain_academic::timetable::lay_out_day;
///
/// let day = lay_out_day(Some("08:00"), 40.0, 4.0, Some(2.0), 20.0).unwrap();
/// assert_eq!(day.len(), 5);
/// assert_eq!(lay_out_day(None, 40.0, 4.0, None, 0.0), Err("Enter the time the first lesson starts."));
/// assert_eq!(lay_out_day(Some("08:00"), 40.0, 4.0, Some(4.0), 20.0), Err("The break comes after one of the lessons, but not the last."));
/// ```
pub fn lay_out_day(
    start: Option<&str>,
    lesson_minutes: f64,
    lessons: f64,
    break_after: Option<f64>,
    break_minutes: f64,
) -> Result<Vec<GeneratedPeriod>, &'static str> {
    let start = start
        .and_then(parse_time)
        .ok_or("Enter the time the first lesson starts.")?;
    let lesson_minutes = whole(lesson_minutes)
        .filter(|m| (10..=180).contains(m))
        .ok_or("A lesson lasts between 10 and 180 minutes.")?;
    let lessons = whole(lessons)
        .filter(|n| (1..=14).contains(n))
        .ok_or("A day has between 1 and 14 lessons.")?;
    let mut plan = DayPlan {
        start,
        lesson_minutes,
        lessons,
        break_after: None,
        break_minutes: None,
    };
    if let Some(after) = break_after {
        plan.break_after = Some(
            whole(after)
                .filter(|n| *n >= 1 && *n < lessons)
                .ok_or("The break comes after one of the lessons, but not the last.")?,
        );
        plan.break_minutes = Some(
            whole(break_minutes)
                .filter(|m| (5..=120).contains(m))
                .ok_or("A break lasts between 5 and 120 minutes.")?,
        );
    }
    plan_day(&plan).ok_or("That day would run past midnight.")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(name: Option<&str>, start: Option<&str>, end: Option<&str>) -> PeriodInput {
        PeriodInput {
            name: name.map(str::to_owned),
            start_time: start.map(str::to_owned),
            end_time: end.map(str::to_owned),
            is_break: Sent::Missing,
        }
    }

    #[test]
    fn the_first_thing_wrong_is_told() {
        let stand = PeriodFields {
            start_time: "09:00".into(),
            end_time: "09:40".into(),
        };
        assert_eq!(
            settle_period(Some(&stand), &input(Some("  "), Some("x"), None)),
            Err("Give the {period} a name.")
        );
        assert_eq!(
            settle_period(Some(&stand), &input(None, Some("x"), None)),
            Err("Enter times as hours and minutes, like 08:30.")
        );
        let mut breaking = input(None, Some("x"), None);
        breaking.is_break = Sent::Null;
        assert_eq!(
            settle_period(Some(&stand), &breaking),
            Err("Enter times as hours and minutes, like 08:30.")
        );
        breaking.start_time = None;
        assert_eq!(
            settle_period(Some(&stand), &breaking),
            Err("Say whether this is a break.")
        );
        assert_eq!(
            settle_period(Some(&stand), &input(None, None, Some("09:00"))),
            Err("{A period} must end after it starts.")
        );
        assert_eq!(
            settle_period(Some(&stand), &input(None, None, Some("9:41")))
                .unwrap()
                .end_time
                .as_deref(),
            Some("09:41")
        );
        assert!(
            settle_period(Some(&stand), &PeriodInput::default())
                .unwrap()
                .is_empty()
        );
    }
}
