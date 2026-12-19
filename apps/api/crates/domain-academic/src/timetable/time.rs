//! Times of day as `HH:MM`, and the school day laid out from a start time.

/// Minutes in a day, less one: the last minute a day may run to.
const LAST_MINUTE: i64 = 24 * 60 - 1;

/// A time of day as `HH:MM`, 24-hour, with the hour padded: `8:05` is `08:05`. `None` for anything
/// else. Surrounding spaces are ignored.
///
/// ```
/// use domain_academic::timetable::parse_time;
///
/// assert_eq!(parse_time("8:05").as_deref(), Some("08:05"));
/// assert_eq!(parse_time(" 23:59 ").as_deref(), Some("23:59"));
/// assert_eq!(parse_time("24:00"), None);
/// assert_eq!(parse_time("12:60"), None);
/// ```
#[must_use]
pub fn parse_time(input: &str) -> Option<String> {
    let trimmed = input.trim_matches(domain_core::text::is_js_space);
    let (hours, minutes) = trimmed.split_once(':')?;
    let digits = |text: &str| text.bytes().all(|b| b.is_ascii_digit());
    if !digits(hours) || !digits(minutes) || minutes.len() != 2 {
        return None;
    }
    let hour: u32 = match hours.len() {
        1 | 2 => hours.parse().ok()?,
        _ => return None,
    };
    let minute: u32 = minutes.parse().ok()?;
    (hour <= 23 && minute <= 59).then(|| format!("{hour:02}:{minute:02}"))
}

/// Minutes after midnight for an `HH:MM` time (0 for a part that is not a number).
///
/// ```
/// use domain_academic::timetable::to_minutes;
///
/// assert_eq!(to_minutes("09:30"), 570);
/// ```
#[must_use]
pub fn to_minutes(time: &str) -> i64 {
    let mut parts = time.split(':').map(|p| p.parse::<i64>().unwrap_or(0));
    let hours = parts.next().unwrap_or(0);
    let minutes = parts.next().unwrap_or(0);
    hours * 60 + minutes
}

/// `HH:MM` for a number of minutes after midnight.
///
/// ```
/// use domain_academic::timetable::from_minutes;
///
/// assert_eq!(from_minutes(570), "09:30");
/// ```
#[must_use]
pub fn from_minutes(total: i64) -> String {
    format!("{:02}:{:02}", total.div_euclid(60), total.rem_euclid(60))
}

/// A stretch of the day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    /// `HH:MM`.
    pub start_time: String,
    /// `HH:MM`.
    pub end_time: String,
}

/// Whether two slots share any time. Slots that meet end to start do not overlap.
///
/// ```
/// use domain_academic::timetable::{Span, overlaps};
///
/// let span = |a: &str, b: &str| Span { start_time: a.into(), end_time: b.into() };
/// assert!(overlaps(&span("09:00", "09:40"), &span("09:30", "10:00")));
/// assert!(!overlaps(&span("09:00", "09:40"), &span("09:40", "10:20")));
/// ```
#[must_use]
pub fn overlaps(a: &Span, b: &Span) -> bool {
    to_minutes(&a.start_time) < to_minutes(&b.end_time)
        && to_minutes(&b.start_time) < to_minutes(&a.end_time)
}

/// One slot of a generated day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedPeriod {
    /// `Period 3` or `Break`.
    pub name: String,
    /// `HH:MM`.
    pub start_time: String,
    /// `HH:MM`.
    pub end_time: String,
    /// Whether it is the break.
    pub is_break: bool,
}

/// How a day is laid out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayPlan {
    /// `HH:MM` the first lesson starts.
    pub start: String,
    /// Minutes in each lesson.
    pub lesson_minutes: i64,
    /// How many lessons.
    pub lessons: i64,
    /// After which lesson the break comes; none when left out.
    pub break_after: Option<i64>,
    /// Minutes the break lasts; a break of zero minutes is no break.
    pub break_minutes: Option<i64>,
}

/// Lays out a school day: lessons of equal length one after another, with a break after the chosen
/// one. `None` when the day would run past 23:59.
///
/// ```
/// use domain_academic::timetable::{DayPlan, plan_day};
///
/// let day = plan_day(&DayPlan {
///     start: "08:00".into(), lesson_minutes: 40, lessons: 3, break_after: Some(2), break_minutes: Some(20),
/// }).unwrap();
/// let names: Vec<_> = day.iter().map(|p| format!("{} {}-{}", p.name, p.start_time, p.end_time)).collect();
/// assert_eq!(names, ["Period 1 08:00-08:40", "Period 2 08:40-09:20", "Break 09:20-09:40", "Period 3 09:40-10:20"]);
/// assert!(plan_day(&DayPlan { start: "22:00".into(), lesson_minutes: 60, lessons: 3, break_after: None, break_minutes: None }).is_none());
/// ```
#[must_use]
pub fn plan_day(plan: &DayPlan) -> Option<Vec<GeneratedPeriod>> {
    let mut result = Vec::new();
    let mut cursor = to_minutes(&plan.start);
    for lesson in 1..=plan.lessons {
        result.push(GeneratedPeriod {
            name: format!("Period {lesson}"),
            start_time: from_minutes(cursor),
            end_time: from_minutes(cursor + plan.lesson_minutes),
            is_break: false,
        });
        cursor += plan.lesson_minutes;
        let break_minutes = plan.break_minutes.unwrap_or(0);
        if plan.break_after == Some(lesson) && break_minutes != 0 && lesson < plan.lessons {
            result.push(GeneratedPeriod {
                name: "Break".to_owned(),
                start_time: from_minutes(cursor),
                end_time: from_minutes(cursor + break_minutes),
                is_break: true,
            });
            cursor += break_minutes;
        }
    }
    (cursor <= LAST_MINUTE).then_some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_are_read_like_the_legacy_regex() {
        for (input, want) in [
            ("08:05", Some("08:05")),
            ("8:05", Some("08:05")),
            ("00:00", Some("00:00")),
            ("19:59", Some("19:59")),
            ("5:5", None),
            ("123:00", None),
            ("1:2:3", None),
            (":30", None),
            ("noon", None),
            ("８:05", None),
            ("08:05\n", Some("08:05")),
        ] {
            assert_eq!(parse_time(input).as_deref(), want, "{input:?}");
        }
    }

    #[test]
    fn a_day_with_a_break_after_the_last_lesson_has_none() {
        let day = plan_day(&DayPlan {
            start: "09:00".into(),
            lesson_minutes: 45,
            lessons: 2,
            break_after: Some(2),
            break_minutes: Some(15),
        })
        .unwrap();
        assert!(day.iter().all(|p| !p.is_break));
    }
}
