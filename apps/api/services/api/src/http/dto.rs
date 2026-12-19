//! Checking a request body the way the legacy validation pipe did (`class-validator`), so the
//! sentence a form shows for a bad field is the same one.
//!
//! The legacy declared `@IsOptional() @IsString() @MaxLength(60)` on a field and reported the first
//! constraint to fail, which — decorators being applied bottom up — is the *last* one written. So a
//! number sent for a text field is told "must be shorter than or equal to 60 characters". That
//! reading is kept here because the screens and the tests of the legacy depend on those sentences;
//! `tests/parity/academic/academic_dto.rs` and `tests/parity/campus/library_dto.rs` hold it to the legacy on seeded
//! bodies.

use api_contract::ApiError;
use serde_json::{Map, Value};

use super::declared::{Check, Declared, Test, judge};

/// One declared field and what it must be.
#[derive(Debug, Clone, Copy)]
pub enum Rule {
    /// Text of at most this many characters, counted as `validator.js` counts them
    /// (`@IsOptional() @IsString() @MaxLength(n)`).
    Text(usize),
    /// A list of at most `max` entries, each one of `allowed` (`@IsArray() @ArrayMaxSize @IsIn`).
    List {
        /// The values an entry may take.
        allowed: &'static [&'static str],
        /// The most entries.
        max: usize,
    },
    /// A whole number, read from a number, a numeric string or a boolean the way JavaScript's
    /// `Number()` does (`@IsOptional() @Type(() => Number) @IsInt()`).
    Whole,
    /// Any other field, with the decorators it was written with.
    Declared(&'static Declared<'static>),
}

/// A body that passed: only the declared fields, with numbers read.
#[derive(Debug, Clone, Default)]
pub struct Checked(Map<String, Value>);

/// What a body said about a field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Field<'a> {
    /// Not mentioned: leave it as it is.
    Missing,
    /// Sent as `null`.
    Null,
    /// Sent with this value.
    Set(&'a Value),
}

impl Checked {
    /// What the body said about `name`.
    #[must_use]
    pub fn field(&self, name: &str) -> Field<'_> {
        match self.0.get(name) {
            None => Field::Missing,
            Some(Value::Null) => Field::Null,
            Some(value) => Field::Set(value),
        }
    }

    /// The text of a field, when it was sent as text.
    #[must_use]
    pub fn text(&self, name: &str) -> Option<&str> {
        self.0.get(name).and_then(Value::as_str)
    }

    /// The whole number of a field, when it was read as one.
    #[must_use]
    pub fn whole(&self, name: &str) -> Option<i64> {
        self.0.get(name).and_then(Value::as_i64)
    }

    /// The kept fields as an object.
    #[must_use]
    pub fn into_value(self) -> Value {
        Value::Object(self.0)
    }
}

fn check_list(name: &str, allowed: &[&str], max: usize, value: &Value) -> Result<Value, ApiError> {
    let each_ok = |v: &Value| v.as_str().is_some_and(|s| allowed.contains(&s));
    let entries_ok = match value {
        Value::Array(items) => items.iter().all(each_ok),
        other => each_ok(other),
    };
    if !entries_ok {
        return Err(ApiError::invalid(format!(
            "each value in {name} must be one of the following values: {}",
            allowed.join(", ")
        )));
    }
    match value {
        Value::Array(items) if items.len() <= max => Ok(value.clone()),
        _ => Err(ApiError::invalid(format!(
            "{name} must contain no more than {max} elements"
        ))),
    }
}

fn check_one(name: &str, rule: Rule, raw: Option<&Value>) -> Result<Option<Value>, ApiError> {
    match rule {
        Rule::Text(max) => judge(
            name,
            raw,
            &Declared {
                optional: true,
                trim: false,
                number: false,
                checks: &[Check::new(Test::IsString), Check::new(Test::MaxLength(max))],
            },
        ),
        Rule::List { allowed, max } => match raw {
            None => Ok(None),
            Some(Value::Null) => Ok(Some(Value::Null)),
            Some(value) => check_list(name, allowed, max, value).map(Some),
        },
        Rule::Whole => judge(
            name,
            raw,
            &Declared {
                optional: true,
                trim: false,
                number: true,
                checks: &[Check::new(Test::Int)],
            },
        ),
        Rule::Declared(declared) => judge(name, raw, declared),
    }
}

fn check_object(object: &Map<String, Value>, rules: &[(&str, Rule)]) -> Result<Checked, ApiError> {
    let mut kept = Map::new();
    for (name, rule) in rules {
        if let Some(value) = check_one(name, *rule, object.get(*name))? {
            kept.insert((*name).to_owned(), value);
        }
    }
    Ok(Checked(kept))
}

/// Checks `body` against the declared fields, in the order the pipe judged them: a class's own
/// fields first, then the ones it inherits, the oldest ancestor's first. Fields not declared are
/// dropped. A `null` body is an empty one; any other body that is not an object is judged as an
/// empty one and, if that passes, refused as not being an object.
///
/// # Errors
///
/// [`ApiError::Invalid`] with the first failing field's sentence.
pub fn check(body: &Value, rules: &[(&str, Rule)]) -> Result<Checked, ApiError> {
    let empty = Map::new();
    match body {
        Value::Null => check_object(&empty, rules),
        Value::Object(map) => check_object(map, rules),
        _ => {
            check_object(&empty, rules)?;
            Err(ApiError::invalid("Validation failed (object is expected)"))
        }
    }
}

/// The query string as the object the pipe saw: every value text.
#[must_use]
pub fn query_object(params: &super::Params) -> Value {
    Value::Object(
        params
            .0
            .iter()
            .map(|(k, v)| (k.clone(), Value::String(v.clone())))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const RULES: [(&str, Rule); 3] = [
        ("name", Rule::Text(5)),
        (
            "days",
            Rule::List {
                allowed: &["mon", "tue"],
                max: 2,
            },
        ),
        ("n", Rule::Whole),
    ];

    fn said(body: &Value) -> String {
        check(body, &RULES).unwrap_err().to_string()
    }

    #[test]
    fn a_failing_field_is_told_in_the_legacy_words() {
        assert!(
            said(&json!({"name": 5}))
                .contains("name must be shorter than or equal to 5 characters")
        );
        assert!(said(&json!({"name": "toolong"})).contains("name must be shorter"));
        assert!(
            said(&json!({"days": ["mon", "x"]}))
                .contains("each value in days must be one of the following values: mon, tue")
        );
        assert!(
            said(&json!({"days": ["mon", "tue", "mon"]}))
                .contains("days must contain no more than 2 elements")
        );
        assert!(
            said(&json!({"days": "mon"})).contains("days must contain no more than 2 elements")
        );
        assert!(said(&json!({"n": "abc"})).contains("n must be an integer number"));
        assert!(said(&json!([1])).contains("Validation failed (object is expected)"));
    }

    #[test]
    fn what_passes_is_kept_and_the_rest_is_dropped() {
        let ok = check(
            &json!({"name": "ab", "n": "3", "days": null, "extra": 1}),
            &RULES,
        )
        .unwrap();
        assert_eq!(ok.into_value(), json!({"name": "ab", "n": 3, "days": null}));
        assert_eq!(
            check(&Value::Null, &RULES).unwrap().field("name"),
            Field::Missing
        );
        assert_eq!(
            check(&json!({"n": true}), &RULES).unwrap().into_value(),
            json!({"n": 1})
        );
    }
}
