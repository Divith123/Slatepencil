//! The `class-validator` decorators beyond `http::declared`
//! (`@IsBoolean`, `@IsIsoDate`, `@IsNumberLike`, `@IsArray`, `@ValidateNested`, `@ValidateIf`, …),
//! judged the way the legacy validation pipe judged them. It follows `http::declared` and
//! `http::dto` rule for rule; once those learn these decorators this module folds into them.

use api_contract::ApiError;
use domain_core::{
    calendar::is_clock,
    text::{is_js_space, js_number},
};
use serde_json::{Map, Value};

use crate::http::{is_uuid, validator_length};

mod prop;

pub(crate) use prop::{Check, Kept, Prop, Test, not_null, not_null_or_blank, text};

enum Seen {
    Missing,
    Json(Value),
    Number(f64),
}

fn js_number_of(value: &Value) -> f64 {
    match value {
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(text) => match text.trim_matches(is_js_space) {
            "Infinity" | "+Infinity" => f64::INFINITY,
            "-Infinity" => f64::NEG_INFINITY,
            trimmed => js_number(trimmed).unwrap_or(f64::NAN),
        },
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::Null => 0.0,
        Value::Array(_) | Value::Object(_) => f64::NAN,
    }
}

#[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
fn number_value(number: f64) -> Value {
    let as_int = number as i64;
    if number.fract() == 0.0 && (as_int as f64 - number).abs() < f64::EPSILON {
        Value::from(as_int)
    } else {
        serde_json::Number::from_f64(number).map_or(Value::Null, Value::Number)
    }
}

fn transform(raw: Option<&Value>, prop: &Prop) -> Seen {
    let Some(value) = raw else {
        return Seen::Missing;
    };
    match value {
        Value::String(text) if prop.trim && !prop.number => {
            Seen::Json(Value::String(text.trim_matches(is_js_space).to_owned()))
        }
        Value::Null => Seen::Json(Value::Null),
        Value::Array(items) if prop.number => Seen::Json(Value::Array(
            items
                .iter()
                .map(|item| number_value(js_number_of(item)))
                .collect(),
        )),
        _ if prop.number => Seen::Number(js_number_of(value)),
        _ => Seen::Json(value.clone()),
    }
}

fn json_of(seen: &Seen) -> Option<&Value> {
    match seen {
        Seen::Json(value) => Some(value),
        _ => None,
    }
}

fn as_number(seen: &Seen) -> Option<f64> {
    match seen {
        Seen::Number(n) => Some(*n),
        Seen::Json(Value::Number(n)) => n.as_f64(),
        _ => None,
    }
}

fn as_text(seen: &Seen) -> Option<&str> {
    json_of(seen).and_then(Value::as_str)
}

/// `/^\d{1,12}([.,]\d{1,4})?$/`.
fn is_number_text(text: &str) -> bool {
    let digits = |part: &str, most: usize| {
        (1..=most).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_digit())
    };
    match text.split_once(['.', ',']) {
        None => digits(text, 12),
        Some((whole, fraction)) => digits(whole, 12) && digits(fraction, 4),
    }
}

fn is_iso_shaped(text: &str) -> bool {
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

#[allow(clippy::cast_precision_loss)]
fn passes(test: Test, seen: &Seen) -> bool {
    match test {
        Test::IsString => as_text(seen).is_some(),
        Test::MaxLength(max) => as_text(seen).is_some_and(|s| validator_length(s) <= max),
        Test::IsIn(allowed) => as_text(seen).is_some_and(|s| allowed.contains(&s)),
        Test::Uuid => as_text(seen).is_some_and(is_uuid),
        Test::Int => as_number(seen).is_some_and(|n| n.is_finite() && n.fract() == 0.0),
        Test::Min(low) => as_number(seen).is_some_and(|n| n >= low as f64),
        Test::Max(high) => as_number(seen).is_some_and(|n| n <= high as f64),
        Test::Boolean => matches!(seen, Seen::Json(Value::Bool(_))),
        Test::IsoDate => as_text(seen).is_some_and(is_iso_shaped),
        Test::NumberLike => match json_of(seen) {
            Some(Value::Number(n)) => n.as_f64().is_some_and(f64::is_finite),
            Some(Value::String(s)) => is_number_text(s.trim_matches(is_js_space)),
            _ => false,
        },
        Test::TextOrTexts => match json_of(seen) {
            Some(Value::String(s)) => s.encode_utf16().count() <= 4000,
            Some(Value::Array(items)) => {
                items.len() <= 500
                    && items
                        .iter()
                        .all(|i| i.as_str().is_some_and(|s| s.encode_utf16().count() <= 400))
            }
            _ => false,
        },
        Test::Array => matches!(seen, Seen::Json(Value::Array(_))),
        Test::ArrayMax(max) => matches!(seen, Seen::Json(Value::Array(a)) if a.len() <= max),
        Test::ArrayNotEmpty => matches!(seen, Seen::Json(Value::Array(a)) if !a.is_empty()),
        Test::NotEmpty => {
            !matches!(seen, Seen::Missing | Seen::Json(Value::Null)) && as_text(seen) != Some("")
        }
        Test::ClockTime => as_text(seen).is_some_and(is_clock),
        Test::Object => matches!(seen, Seen::Json(Value::Object(_))),
        Test::EachString => each(seen, Value::is_string),
        Test::EachMaxLength(max) => each(seen, |v| {
            v.as_str().is_some_and(|s| validator_length(s) <= max)
        }),
        Test::EachUuid => each(seen, |v| v.as_str().is_some_and(is_uuid)),
        Test::NumberOrText => match json_of(seen) {
            Some(Value::Null) => true,
            Some(Value::Number(n)) => n.as_f64().is_some_and(f64::is_finite),
            Some(Value::String(s)) => s.encode_utf16().count() <= 40,
            _ => false,
        },
        Test::Matches(accepts) => as_text(seen).is_some_and(accepts),
    }
}

/// `{ each: true }`: every entry of a list passes, or the value itself when it is not a list.
fn each(seen: &Seen, entry: impl Fn(&Value) -> bool) -> bool {
    match json_of(seen) {
        Some(Value::Array(items)) => items.iter().all(entry),
        Some(value) => entry(value),
        None => false,
    }
}

fn sentence(name: &str, check: &Check) -> String {
    if let Some(message) = check.message {
        return message.to_owned();
    }
    match check.test {
        Test::IsString => format!("{name} must be a string"),
        Test::ArrayNotEmpty | Test::NotEmpty => format!("{name} should not be empty"),
        Test::MaxLength(max) => format!("{name} must be shorter than or equal to {max} characters"),
        Test::IsIn(allowed) => format!(
            "{name} must be one of the following values: {}",
            allowed.join(", ")
        ),
        Test::Uuid => format!("{name} must be a UUID"),
        Test::Int => format!("{name} must be an integer number"),
        Test::Min(low) => format!("{name} must not be less than {low}"),
        Test::Max(high) => format!("{name} must not be greater than {high}"),
        Test::Boolean => format!("{name} must be a boolean value"),
        Test::IsoDate => "Use a date written as YYYY-MM-DD.".to_owned(),
        Test::NumberLike => "Enter a number.".to_owned(),
        Test::TextOrTexts => "Enter text, or a list of text.".to_owned(),
        Test::Array => format!("{name} must be an array"),
        Test::ArrayMax(max) => format!("{name} must contain no more than {max} elements"),
        Test::ClockTime => "Use a time written as HH:MM.".to_owned(),
        Test::Object => format!("{name} must be an object"),
        Test::EachString => format!("each value in {name} must be a string"),
        Test::EachMaxLength(max) => {
            format!("each value in {name} must be shorter than or equal to {max} characters")
        }
        Test::EachUuid => format!("each value in {name} must be a UUID"),
        Test::NumberOrText => "Type a number, or A if they were absent.".to_owned(),
        Test::Matches(_) => format!("{name} must match the required pattern"),
    }
}

fn value_of(seen: Seen) -> Option<Value> {
    match seen {
        Seen::Missing => None,
        Seen::Json(value) => Some(value),
        Seen::Number(n) => Some(number_value(n)),
    }
}

/// Judges one field. On success the value the handler sees, or `None` when it stays absent.
fn judge(prop: &Prop, raw: Option<&Value>) -> Result<Option<Value>, ApiError> {
    let raw = raw.filter(|v| !(prop.blank_absent && v.as_str() == Some("")));
    let seen = transform(raw, prop);
    let nullish = matches!(seen, Seen::Missing | Seen::Json(Value::Null));
    if (prop.optional && nullish) || prop.valid_if.is_some_and(|when| !when(json_of(&seen))) {
        return Ok(value_of(seen));
    }
    if let Some(failed) = prop.checks.iter().rev().find(|c| !passes(c.test, &seen)) {
        return Err(ApiError::invalid(sentence(prop.name, failed)));
    }
    match (prop.nested, value_of(seen)) {
        (Some(props), Some(value)) => nested(prop.name, props, value).map(Some),
        (_, value) => Ok(value),
    }
}

/// `@ValidateNested({ each: true })`: an array's entries (or an object) judged against the class
/// they hold, in order: an entry that is neither an object nor an array (`null` included) fails
/// there, and an entry that is an array has its own entries judged the same way.
fn nested(name: &str, props: &'static [Prop], value: Value) -> Result<Value, ApiError> {
    match value {
        Value::Null => Ok(Value::Null),
        Value::Array(items) => items
            .into_iter()
            .map(|item| match item {
                Value::Object(_) | Value::Array(_) => nested(name, props, item),
                _ => Err(not_an_object(name)),
            })
            .collect::<Result<Vec<_>, _>>()
            .map(Value::Array),
        Value::Object(map) => check_object(&map, props).map(Kept::into_value),
        _ => Err(not_an_object(name)),
    }
}

fn not_an_object(name: &str) -> ApiError {
    ApiError::invalid(format!(
        "each value in nested property {name} must be either object or array"
    ))
}

fn check_object(object: &Map<String, Value>, props: &'static [Prop]) -> Result<Kept, ApiError> {
    let mut kept = Map::new();
    for prop in props {
        if let Some(value) = judge(prop, object.get(prop.name))? {
            kept.insert(prop.name.to_owned(), value);
        }
    }
    Ok(Kept(kept))
}

/// Checks `body` against the declared fields in the order the pipe judged them (a class's own
/// fields first, then the ones it inherits). A `null` body is an empty one.
///
/// # Errors
///
/// [`ApiError::Invalid`] with the first failing field's sentence.
pub(crate) fn check(body: &Value, props: &'static [Prop]) -> Result<Kept, ApiError> {
    let empty = Map::new();
    match body {
        Value::Null => check_object(&empty, props),
        Value::Object(map) => check_object(map, props),
        _ => {
            // JavaScript reads `entries` off an array and finds the method of that name, so a
            // body that is a list is judged as one that sent something that is not a list.
            let mut judged = empty;
            if body.is_array() && props.iter().any(|p| p.name == "entries") {
                judged.insert("entries".to_owned(), Value::Bool(true));
            }
            check_object(&judged, props)?;
            Err(ApiError::invalid("Validation failed (object is expected)"))
        }
    }
}
