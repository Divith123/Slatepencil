//! The school's own calendar entries: what an entry is once it is read and checked against itself,
//! and how long a range may be asked for.

use domain_core::calendar::{days_between, is_clock, is_day};
use domain_core::text::is_js_space;

/// Entry types that close the school: they mark days off and are for everyone.
const DAY_OFF: [&str; 3] = ["holiday", "vacation", "closure"];
/// The longest range the calendar is read for at once: a few weeks either side of a month view.
pub const MAX_RANGE_DAYS: i64 = 62;

/// Whether an entry type closes the school.
#[must_use]
pub fn is_day_off(kind: &str) -> bool {
    DAY_OFF.contains(&kind)
}

/// An entry as it will be stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryFields {
    /// What it is called.
    pub title: String,
    /// `holiday`, `exam`, `event`, `vacation`, `meeting` or `closure`.
    pub kind: String,
    /// First day.
    pub start_date: String,
    /// Last day.
    pub end_date: String,
    /// `HH:MM`, or `None` for all day.
    pub start_time: Option<String>,
    /// `HH:MM`, or `None` for all day.
    pub end_time: Option<String>,
    /// Where.
    pub location: String,
    /// `everyone` or `staff`.
    pub audience: String,
    /// More about it.
    pub description: String,
}

/// What a request said about a time.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Time {
    /// Not mentioned: keep what is stored.
    #[default]
    Keep,
    /// Sent as `null`: clear it.
    Clear,
    /// Sent with a value.
    Set(String),
}

/// What a change may give; anything left out keeps its stored value.
#[derive(Debug, Clone, Default)]
pub struct EntryInput {
    /// The title.
    pub title: Option<String>,
    /// The type.
    pub kind: Option<String>,
    /// First day.
    pub start_date: Option<String>,
    /// Last day.
    pub end_date: Option<String>,
    /// Start time.
    pub start_time: Time,
    /// End time.
    pub end_time: Time,
    /// Where.
    pub location: Option<String>,
    /// Who for.
    pub audience: Option<String>,
    /// More.
    pub description: Option<String>,
}

/// A day the calendar accepts: a real one, in the years 2000 to 2100 (anything else is a slip).
fn day_of(text: Option<&str>) -> Option<String> {
    let t = text?;
    let year: i64 = t.get(..4)?.parse().ok()?;
    (is_day(t) && (2000..=2100).contains(&year)).then(|| t.to_owned())
}

fn time_of(input: &Time, stored: Option<&String>) -> Option<String> {
    match input {
        Time::Keep => stored.cloned(),
        Time::Clear => None,
        Time::Set(t) => Some(t.clone()),
    }
}

/// Applies a change to an entry (or to a blank one, for a new entry) and checks the result: a
/// title, real dates in order, both times or neither, and times only on a single day. Every message
/// says what to fix, in the words of the form.
///
/// # Errors
///
/// The sentence the form shows.
pub fn settle_entry(
    current: Option<&EntryFields>,
    input: &EntryInput,
) -> Result<EntryFields, String> {
    let title = input
        .title
        .as_deref()
        .or(current.map(|c| c.title.as_str()))
        .unwrap_or("")
        .trim_matches(is_js_space)
        .to_owned();
    if title.is_empty() {
        return Err("Give the entry a title.".to_owned());
    }
    let kind = input
        .kind
        .clone()
        .or_else(|| current.map(|c| c.kind.clone()))
        .unwrap_or_else(|| "event".to_owned());
    let start_date = day_of(
        input
            .start_date
            .as_deref()
            .or(current.map(|c| c.start_date.as_str())),
    )
    .ok_or("Choose the day it starts.")?;
    let end_date = day_of(
        input
            .end_date
            .as_deref()
            .or(current.map(|c| c.end_date.as_str()))
            .or(Some(start_date.as_str())),
    )
    .ok_or("Choose the day it ends.")?;
    if end_date < start_date {
        return Err("It cannot end before it starts.".to_owned());
    }
    let start_time = time_of(
        &input.start_time,
        current.and_then(|c| c.start_time.as_ref()),
    );
    let end_time = time_of(&input.end_time, current.and_then(|c| c.end_time.as_ref()));
    if start_time.is_some() != end_time.is_some() {
        return Err("Give both a start and an end time, or neither for all day.".to_owned());
    }
    if let (Some(start), Some(end)) = (&start_time, &end_time) {
        if end_date != start_date {
            return Err("An entry with times happens on one day.".to_owned());
        }
        if end <= start {
            return Err("It must end after it starts.".to_owned());
        }
        if is_day_off(&kind) {
            return Err("A day off lasts the whole day.".to_owned());
        }
    }
    let audience = if is_day_off(&kind) {
        "everyone".to_owned()
    } else {
        input
            .audience
            .clone()
            .or_else(|| current.map(|c| c.audience.clone()))
            .unwrap_or_else(|| "everyone".to_owned())
    };
    Ok(EntryFields {
        title,
        kind,
        start_date,
        end_date,
        start_time,
        end_time,
        location: input
            .location
            .clone()
            .or_else(|| current.map(|c| c.location.clone()))
            .unwrap_or_default(),
        audience,
        description: input
            .description
            .clone()
            .or_else(|| current.map(|c| c.description.clone()))
            .unwrap_or_default(),
    })
}

/// Checks a range asked for: real days, in order, and no longer than [`MAX_RANGE_DAYS`].
///
/// # Errors
///
/// The sentence to show.
pub fn read_range(from: &str, to: &str) -> Result<(String, String), String> {
    let (Some(start), Some(end)) = (day_of(Some(from)), day_of(Some(to))) else {
        return Err("Choose real days to show.".to_owned());
    };
    if end < start {
        return Err("The range ends before it starts.".to_owned());
    }
    if days_between(&start, &end).is_some_and(|d| d > MAX_RANGE_DAYS) {
        return Err(format!("Show at most {MAX_RANGE_DAYS} days at a time."));
    }
    Ok((start, end))
}

/// Whether text is a time of day `HH:MM`.
#[must_use]
pub fn is_time(text: &str) -> bool {
    is_clock(text)
}
