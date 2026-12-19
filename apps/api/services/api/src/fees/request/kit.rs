//! Reading a request body the way the legacy validation pipe did, for the decorators
//! [`crate::http::Declared`] does not cover: `@IsIsoDate()`, `@BlankIsAbsent()` and the array and
//! boolean decorators. Fields are judged in the order the DTO class declared them, the first that
//! fails giving its sentence; fields the DTO does not declare are dropped.
//!
//! The money, scholarship, accounting and rollover modules share it. It belongs beside
//! `http::check`; it is here only because `http/` is not this module's to change.

use api_contract::ApiError;
use serde_json::{Map, Value};

use crate::http::{Declared, judge};

/// How one field is read.
#[derive(Clone, Copy)]
pub(crate) enum Spec {
    /// Decorators `http::judge` knows.
    Declared(&'static Declared<'static>),
    /// `@IsIsoDate(message)`: text shaped `YYYY-MM-DD`, optional when `optional`.
    Day {
        optional: bool,
        message: &'static str,
    },
    /// `@BlankIsAbsent()` after the other transforms: text that is empty is read as not sent.
    Blank(&'static Declared<'static>),
    /// Anything else, read by a function.
    Custom(fn(&str, Option<&Value>) -> Result<Option<Value>, ApiError>),
}

/// What a body kept: only the declared fields that were sent, with numbers read.
#[derive(Debug, Clone, Default)]
pub struct Kept(Map<String, Value>);

impl Kept {
    /// The raw value of a field, `null` included.
    pub(crate) fn get(&self, name: &str) -> Option<&Value> {
        self.0.get(name)
    }

    /// The text of a field, when it was sent as text.
    pub(crate) fn text(&self, name: &str) -> Option<&str> {
        self.0.get(name).and_then(Value::as_str)
    }

    /// The kept fields as an object.
    #[must_use]
    pub fn into_value(self) -> Value {
        Value::Object(self.0)
    }
}

/// `^\d{4}-\d{2}-\d{2}$`: the shape of a day, not whether it exists.
pub(crate) fn day_shaped(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| {
            if matches!(i, 4 | 7) {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        })
}

fn read_day(optional: bool, message: &str, raw: Option<&Value>) -> Result<Option<Value>, ApiError> {
    if optional && raw.is_none_or(Value::is_null) {
        return Ok(raw.cloned());
    }
    match raw {
        Some(Value::String(text)) if day_shaped(text) => Ok(raw.cloned()),
        _ => Err(ApiError::invalid(message)),
    }
}

fn read_one(name: &str, spec: Spec, raw: Option<&Value>) -> Result<Option<Value>, ApiError> {
    match spec {
        Spec::Declared(declared) => judge(name, raw, declared),
        Spec::Day { optional, message } => read_day(optional, message, raw),
        Spec::Blank(declared) => {
            let blank = matches!(raw, Some(Value::String(text)) if declared_trim(declared, text).is_empty());
            judge(name, if blank { None } else { raw }, declared)
        }
        Spec::Custom(read) => read(name, raw),
    }
}

/// The text a `@Trim()` field holds before `@BlankIsAbsent()` looks at it.
fn declared_trim<'a>(declared: &Declared<'_>, text: &'a str) -> &'a str {
    if declared.trim {
        text.trim_matches(domain_core::text::is_js_space)
    } else {
        text
    }
}

/// Judges `body` against the declared fields.
///
/// A `null` body is an empty one; any other body that is not an object is judged as an empty one
/// and, if that passes, refused as not being an object, as the pipe did.
///
/// # Errors
///
/// [`ApiError::Invalid`] with the sentence of the first field that fails.
pub(crate) fn check_all(body: &Value, rules: &[(&str, Spec)]) -> Result<Kept, ApiError> {
    let empty = Map::new();
    let (object, whole) = match body {
        Value::Object(map) => (map, true),
        Value::Null => (&empty, true),
        _ => (&empty, false),
    };
    let mut kept = Map::new();
    for (name, spec) in rules {
        if let Some(value) = read_one(name, *spec, object.get(*name))? {
            kept.insert((*name).to_owned(), value);
        }
    }
    if whole {
        Ok(Kept(kept))
    } else {
        Err(ApiError::invalid("Validation failed (object is expected)"))
    }
}

/// `@IsOptional() @IsBoolean()`.
pub(crate) fn flag(name: &str, raw: Option<&Value>) -> Result<Option<Value>, ApiError> {
    match raw {
        None => Ok(None),
        Some(Value::Null) => Ok(Some(Value::Null)),
        Some(Value::Bool(_)) => Ok(raw.cloned()),
        Some(_) => Err(ApiError::invalid(format!("{name} must be a boolean value"))),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::http::{Check, Test};

    const ID: Declared<'static> = Declared {
        optional: true,
        trim: true,
        number: false,
        checks: &[Check::new(Test::Uuid)],
    };
    const RULES: [(&str, Spec); 3] = [
        (
            "on",
            Spec::Day {
                optional: false,
                message: "Pick a day.",
            },
        ),
        ("id", Spec::Blank(&ID)),
        ("flag", Spec::Custom(flag)),
    ];

    fn said(body: &Value) -> String {
        check_all(body, &RULES).unwrap_err().to_string()
    }

    #[test]
    fn days_blanks_and_flags_are_judged_like_the_pipe() {
        assert_eq!(said(&json!({})), "Pick a day.");
        assert_eq!(said(&json!({"on": "2026-1-01"})), "Pick a day.");
        assert_eq!(
            said(&json!({"on": "2026-02-30", "id": "x"})),
            "id must be a UUID"
        );
        assert_eq!(
            said(&json!({"on": "2026-02-30", "flag": "yes"})),
            "flag must be a boolean value"
        );
        let kept = check_all(&json!({"on": "2026-02-30", "id": "  ", "x": 1}), &RULES).unwrap();
        assert_eq!(kept.into_value(), json!({"on": "2026-02-30"}));
        assert_eq!(said(&json!([1])), "Pick a day.");
    }
}
