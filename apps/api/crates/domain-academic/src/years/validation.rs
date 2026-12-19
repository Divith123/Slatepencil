//! What a request may say about a year or a term, in the legacy's words.

use domain_core::{
    calendar::is_day,
    text::{collapse_spaces, is_js_space},
};
use serde_json::Value;

/// The kinds of term.
pub const PERIOD_TYPES: [&str; 4] = ["term", "semester", "trimester", "quarter"];
/// Where a term is in its life.
pub const PERIOD_STATUSES: [&str; 3] = ["upcoming", "active", "completed"];
/// The week days, Monday first.
const WEEK_DAYS: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
/// Every Saturday rule an institution can keep.
const SATURDAY_RULES: [&str; 4] = ["none", "second", "first-third", "second-fourth"];

/// A calendar date from a request: a string written `YYYY-MM-DD` that names a day that exists.
///
/// The legacy also accepted `2026-02-30` (JavaScript's lenient `Date.parse`), and then the database
/// refused it with a 500. A day that does not exist is now refused here, in the same words, with a
/// 400. Year 0000 is refused too: the database has no such year.
///
/// ```
/// use domain_academic::years::read_date;
/// use serde_json::json;
///
/// assert_eq!(read_date(Some(&json!("2026-02-28"))).as_deref(), Some("2026-02-28"));
/// assert_eq!(read_date(Some(&json!("2026-02-30"))), None);
/// assert_eq!(read_date(Some(&json!(5))), None);
/// ```
#[must_use]
pub fn read_date(value: Option<&Value>) -> Option<String> {
    let text = value?.as_str()?;
    (is_day(text) && !text.starts_with("0000")).then(|| text.to_owned())
}

/// A required name, trimmed and with runs of spaces made one, of at most `max` UTF-16 units (as
/// JavaScript counts a string's length).
///
/// # Errors
///
/// The sentence to show: `<field> is required.` or `<field> is too long.`
///
/// ```
/// use domain_academic::years::label;
/// use serde_json::json;
///
/// assert_eq!(label(Some(&json!("  Term   One ")), 60, "Term name").unwrap(), "Term One");
/// assert_eq!(label(Some(&json!("")), 60, "Term name").unwrap_err(), "Term name is required.");
/// ```
pub fn label(value: Option<&Value>, max: usize, field: &str) -> Result<String, String> {
    let text = value
        .and_then(Value::as_str)
        .map(|t| t.trim_matches(is_js_space))
        .filter(|t| !t.is_empty())
        .ok_or_else(|| format!("{field} is required."))?;
    let cleaned = collapse_spaces(text);
    if cleaned.encode_utf16().count() > max {
        return Err(format!("{field} is too long."));
    }
    Ok(cleaned)
}

/// The end must not come before the start.
///
/// # Errors
///
/// The legacy sentence.
pub fn assert_ordered(start: &str, end: &str) -> Result<(), String> {
    if end < start {
        return Err("End date must be on or after the start date.".to_owned());
    }
    Ok(())
}

/// A date inside a year's range (plain string comparison: ISO dates sort as text).
///
/// # Errors
///
/// `<field> must fall within the {academicYear}.`
pub fn assert_within(
    date: &str,
    year_start: &str,
    year_end: &str,
    field: &str,
) -> Result<(), String> {
    if date < year_start || date > year_end {
        return Err(format!("{field} must fall within the {{academicYear}}."));
    }
    Ok(())
}

/// The week days in what was sent, in the order sent and each once; anything else is dropped.
#[must_use]
pub fn working_week_of(value: Option<&Value>) -> Vec<String> {
    let Some(Value::Array(items)) = value else {
        return Vec::new();
    };
    let mut out: Vec<String> = Vec::new();
    for item in items {
        let known = item.as_str().filter(|d| WEEK_DAYS.contains(d));
        if let Some(day) = known.filter(|d| !out.iter().any(|seen| seen == d)) {
            out.push(day.to_owned());
        }
    }
    out
}

/// Whether text names a Saturday rule.
#[must_use]
pub fn saturday_rule_known(text: &str) -> bool {
    SATURDAY_RULES.contains(&text)
}
