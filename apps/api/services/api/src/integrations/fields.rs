//! Request bodies and query strings whose DTOs used decorators `http::Declared` does not cover
//! (arrays, booleans, objects), judged in the same order and with the same sentences as the legacy
//! validation pipe: the class's own fields in the order written, and for each field the last
//! decorator written first, the first that fails giving the sentence. The three modules of this
//! slice (integrations, workflows, bulk) share it.

use api_contract::ApiError;
use serde_json::{Map, Value};

use crate::http::{Declared, judge};

/// Judges one field. `raw` is `None` when the request did not mention it; on success the value the
/// handler sees, or `None` when the field stays absent.
pub(crate) type Judge = fn(&str, Option<&Value>) -> Result<Option<Value>, ApiError>;

/// A DTO: its fields, in the order the pipe judges them.
pub(crate) type Fields<'a> = &'a [(&'static str, Judge)];

/// Checks `body` against `fields`. A `null` body is an empty one; any other body that is not an
/// object is judged as an empty one and, if that passes, refused as not being an object. Fields not
/// declared are dropped.
///
/// # Errors
///
/// [`ApiError::Invalid`] with the first failing field's sentence.
pub(crate) fn run(body: &Value, fields: Fields<'_>) -> Result<Map<String, Value>, ApiError> {
    let empty = Map::new();
    let object = match body {
        Value::Null => &empty,
        Value::Object(map) => map,
        _ => {
            read(&empty, fields)?;
            return Err(ApiError::invalid("Validation failed (object is expected)"));
        }
    };
    read(object, fields)
}

fn read(object: &Map<String, Value>, fields: Fields<'_>) -> Result<Map<String, Value>, ApiError> {
    let mut kept = Map::new();
    for (name, judge) in fields {
        if let Some(value) = judge(name, object.get(*name))? {
            kept.insert((*name).to_owned(), value);
        }
    }
    Ok(kept)
}

/// A field declared with `http::Declared` decorators.
pub(crate) fn declared(
    name: &str,
    raw: Option<&Value>,
    rule: &Declared<'_>,
) -> Result<Option<Value>, ApiError> {
    judge(name, raw, rule)
}

/// As [`declared`], for a query string where a blank value means "not given" (`@BlankIsAbsent()`).
pub(crate) fn blank_is_absent(
    name: &str,
    raw: Option<&Value>,
    rule: &Declared<'_>,
) -> Result<Option<Value>, ApiError> {
    let raw = raw.filter(|v| v.as_str() != Some(""));
    judge(name, raw, rule)
}

/// What each entry of an array must be.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Each {
    /// `@IsString({ each: true })`.
    Text,
    /// `@IsObject({ each: true, message })`.
    Object(&'static str),
}

/// `@IsOptional() @IsArray() @ArrayMaxSize(max) <each>`: an entry that is not what is wanted is told
/// first, then a list that is too long or not a list.
pub(crate) fn array(
    name: &str,
    raw: Option<&Value>,
    max: usize,
    each: Each,
) -> Result<Option<Value>, ApiError> {
    let Some(value) = raw.filter(|v| !v.is_null()) else {
        return Ok(raw.cloned());
    };
    let entry_ok = |v: &Value| match each {
        Each::Text => v.is_string(),
        Each::Object(_) => v.is_object(),
    };
    let all_ok = match value {
        Value::Array(items) => items.iter().all(entry_ok),
        other => entry_ok(other),
    };
    if !all_ok {
        return Err(ApiError::invalid(match each {
            Each::Text => format!("each value in {name} must be a string"),
            Each::Object(message) => message.to_owned(),
        }));
    }
    match value {
        Value::Array(items) if items.len() <= max => Ok(Some(value.clone())),
        _ => Err(ApiError::invalid(format!(
            "{name} must contain no more than {max} elements"
        ))),
    }
}

/// `@IsOptional() @IsBoolean()`.
pub(crate) fn boolean(name: &str, raw: Option<&Value>) -> Result<Option<Value>, ApiError> {
    match raw {
        None | Some(Value::Null | Value::Bool(_)) => Ok(raw.cloned()),
        Some(_) => Err(ApiError::invalid(format!("{name} must be a boolean value"))),
    }
}

/// `@IsOptional() @IsObject()`.
pub(crate) fn object(name: &str, raw: Option<&Value>) -> Result<Option<Value>, ApiError> {
    match raw {
        None | Some(Value::Null | Value::Object(_)) => Ok(raw.cloned()),
        Some(_) => Err(ApiError::invalid(format!("{name} must be an object"))),
    }
}

/// The text of a kept field.
pub(crate) fn text<'a>(kept: &'a Map<String, Value>, name: &str) -> Option<&'a str> {
    kept.get(name).and_then(Value::as_str)
}

/// A kept field, `null` read as absent (the legacy `?? default`).
pub(crate) fn present<'a>(kept: &'a Map<String, Value>, name: &str) -> Option<&'a Value> {
    kept.get(name).filter(|v| !v.is_null())
}

/// The strings of a kept array field.
pub(crate) fn strings(kept: &Map<String, Value>, name: &str) -> Option<Vec<String>> {
    kept.get(name).and_then(Value::as_array).map(|items| {
        items
            .iter()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect()
    })
}
