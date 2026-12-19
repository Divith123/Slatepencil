//! Reading the body of a calendar entry, with the sentences of the form.

use api_contract::ApiError;
use domain_academic::calendar::{EntryInput, Time, is_time};
use domain_core::text::is_js_space;
use serde_json::Value;

const TYPES: [&str; 6] = ["holiday", "exam", "event", "vacation", "meeting", "closure"];
const AUDIENCES: [&str; 2] = ["everyone", "staff"];
const KIND: &str = "Choose what kind of day it is.";
const DATE: &str = "Use a date written as YYYY-MM-DD.";
const CLOCK: &str = "Use a time written as HH:MM.";

fn present<'a>(body: &'a Value, name: &str) -> Option<&'a Value> {
    body.get(name).filter(|v| !v.is_null())
}

fn trimmed(
    body: &Value,
    name: &str,
    max: usize,
    message: &str,
) -> Result<Option<String>, ApiError> {
    match present(body, name) {
        None => Ok(None),
        Some(Value::String(s)) => {
            let t = s.trim_matches(is_js_space);
            if t.chars().count() > max {
                return Err(ApiError::invalid(message));
            }
            Ok(Some(t.to_owned()))
        }
        Some(_) => Err(ApiError::invalid(message)),
    }
}

fn one_of(
    body: &Value,
    name: &str,
    allowed: &[&str],
    message: &str,
) -> Result<Option<String>, ApiError> {
    match present(body, name) {
        None => Ok(None),
        Some(Value::String(s)) if allowed.contains(&s.as_str()) => Ok(Some(s.clone())),
        Some(_) => Err(ApiError::invalid(message)),
    }
}

fn day(body: &Value, name: &str) -> Result<Option<String>, ApiError> {
    match present(body, name) {
        None => Ok(None),
        Some(Value::String(s))
            if s.len() == 10
                && s.bytes().enumerate().all(|(i, b)| {
                    if i == 4 || i == 7 {
                        b == b'-'
                    } else {
                        b.is_ascii_digit()
                    }
                }) =>
        {
            Ok(Some(s.clone()))
        }
        Some(_) => Err(ApiError::invalid(DATE)),
    }
}

fn clock(body: &Value, name: &str) -> Result<Time, ApiError> {
    match body.get(name) {
        None => Ok(Time::Keep),
        // A blank box means "not given"; `null` clears the time.
        Some(Value::String(s)) if s.is_empty() => Ok(Time::Keep),
        Some(Value::Null) => Ok(Time::Clear),
        Some(Value::String(s)) if is_time(s) => Ok(Time::Set(s.clone())),
        Some(_) => Err(ApiError::invalid(CLOCK)),
    }
}

/// Reads the body of an entry. With `year_form`, the older `eventType` field names the type when
/// `type` is absent, as the year settings send it.
///
/// # Errors
///
/// The sentence for the first field that is wrong.
pub(super) fn entry(body: &Value, year_form: bool) -> Result<EntryInput, ApiError> {
    let event_type = if year_form {
        one_of(body, "eventType", &TYPES, KIND)?
    } else {
        None
    };
    let title = trimmed(body, "title", 80, "Keep the title under 80 characters.")?;
    let kind = one_of(body, "type", &TYPES, KIND)?.or(event_type);
    let start_date = day(body, "startDate")?;
    let end_date = day(body, "endDate")?;
    let start_time = clock(body, "startTime")?;
    let end_time = clock(body, "endTime")?;
    Ok(EntryInput {
        title,
        kind,
        start_date,
        end_date,
        start_time,
        end_time,
        location: trimmed(
            body,
            "location",
            120,
            "Keep the place under 120 characters.",
        )?,
        audience: one_of(body, "audience", &AUDIENCES, "Choose who it is for.")?,
        description: trimmed(
            body,
            "description",
            400,
            "Keep the note under 400 characters.",
        )?,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn said(body: &Value) -> String {
        entry(body, false).unwrap_err().to_string()
    }

    #[test]
    fn each_field_is_judged_in_the_words_of_the_form() {
        assert_eq!(
            said(&json!({"title": "x".repeat(81)})),
            "Keep the title under 80 characters."
        );
        assert_eq!(said(&json!({"type": "party"})), KIND);
        assert_eq!(said(&json!({"startDate": "2026-1-1"})), DATE);
        assert_eq!(said(&json!({"startTime": "9am"})), CLOCK);
        assert_eq!(
            said(&json!({"location": "x".repeat(121)})),
            "Keep the place under 120 characters."
        );
        assert_eq!(
            said(&json!({"audience": "parents"})),
            "Choose who it is for."
        );
        assert_eq!(
            said(&json!({"description": "x".repeat(401)})),
            "Keep the note under 400 characters."
        );
    }

    #[test]
    fn blank_and_null_times_mean_different_things() {
        let blank = entry(&json!({"startTime": "", "endTime": null}), false).unwrap();
        assert_eq!(
            (blank.start_time, blank.end_time),
            (Time::Keep, Time::Clear)
        );
        let set = entry(
            &json!({"startTime": "09:00", "title": "  Assembly "}),
            false,
        )
        .unwrap();
        assert_eq!(
            (set.start_time, set.title.as_deref()),
            (Time::Set("09:00".into()), Some("Assembly"))
        );
    }

    #[test]
    fn the_year_form_may_name_the_type_eventtype() {
        assert_eq!(
            entry(&json!({"eventType": "holiday"}), true)
                .unwrap()
                .kind
                .as_deref(),
            Some("holiday")
        );
        assert_eq!(
            entry(&json!({"type": "exam", "eventType": "holiday"}), true)
                .unwrap()
                .kind
                .as_deref(),
            Some("exam")
        );
        assert_eq!(
            entry(&json!({"eventType": "holiday"}), false).unwrap().kind,
            None
        );
        assert_eq!(
            entry(&json!({"eventType": "nope"}), true)
                .unwrap_err()
                .to_string(),
            KIND
        );
    }
}
