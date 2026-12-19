//! The `class-validator` decorators a legacy DTO field carried, judged the way the validation pipe
//! judged them: the transforms first (`@Trim()`, `@Type(() => Number)`), then the constraints from
//! the last one written to the first, the first that fails giving the sentence.

use api_contract::ApiError;
use domain_core::text::{is_js_space, js_number};
use serde_json::Value;

use super::is_uuid;

/// One constraint decorator.
#[derive(Debug, Clone, Copy)]
pub enum Test {
    /// `@IsString()`.
    IsString,
    /// `@IsNotEmpty()`: not `""`, `null` or absent.
    NotEmpty,
    /// `@MaxLength(n)`: text of at most `n` characters, counted as `validator.js` counts them.
    MaxLength(usize),
    /// `@IsIn([...])`: one of these strings, exactly.
    IsIn(&'static [&'static str]),
    /// `@IsUUID("all")`.
    Uuid,
    /// `@IsInt()`.
    Int,
    /// `@Min(n)`.
    Min(i64),
    /// `@Max(n)`.
    Max(i64),
}

/// A constraint and the message the DTO gave it; `None` keeps `class-validator`'s own sentence.
#[derive(Debug, Clone, Copy)]
pub struct Check {
    /// What is tested.
    pub test: Test,
    /// The sentence when it fails.
    pub message: Option<&'static str>,
}

impl Check {
    /// A constraint with `class-validator`'s own sentence.
    #[must_use]
    pub const fn new(test: Test) -> Self {
        Self {
            test,
            message: None,
        }
    }

    /// A constraint with the DTO's sentence.
    #[must_use]
    pub const fn said(test: Test, message: &'static str) -> Self {
        Self {
            test,
            message: Some(message),
        }
    }
}

/// A field as the DTO declared it.
#[derive(Debug, Clone, Copy)]
pub struct Declared<'a> {
    /// `@IsOptional()`: an absent or `null` field passes untouched.
    pub optional: bool,
    /// `@Trim()`: text loses the spaces at either end before it is judged.
    pub trim: bool,
    /// `@Type(() => Number)`: the value is read as JavaScript's `Number()` reads it.
    pub number: bool,
    /// The constraints in the order they are written, top to bottom.
    pub checks: &'a [Check],
}

/// A value after the transforms.
enum Seen {
    Missing,
    Json(Value),
    Number(f64),
}

/// JavaScript's `Number(value)` for what a JSON body can hold (arrays are handled by the caller).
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

/// A number as JSON: whole numbers that fit stay integers, as `JSON.stringify` writes them.
fn number_value(number: f64) -> Value {
    #[allow(clippy::cast_possible_truncation)]
    let as_int = number as i64;
    #[allow(clippy::cast_precision_loss)]
    let exact = number.fract() == 0.0 && (as_int as f64 - number).abs() < f64::EPSILON;
    if exact {
        Value::from(as_int)
    } else {
        serde_json::Number::from_f64(number).map_or(Value::Null, Value::Number)
    }
}

/// The length `validator.js` gives text: code points, not counting the emoji and text
/// presentation selectors (U+FE0F, U+FE0E).
#[must_use]
pub fn validator_length(text: &str) -> usize {
    text.chars()
        .filter(|c| !matches!(c, '\u{fe0e}' | '\u{fe0f}'))
        .count()
}

fn transform(raw: Option<&Value>, declared: &Declared<'_>) -> Seen {
    let Some(value) = raw else {
        return Seen::Missing;
    };
    match value {
        Value::String(text) if declared.trim && !declared.number => {
            Seen::Json(Value::String(text.trim_matches(is_js_space).to_owned()))
        }
        Value::Null => Seen::Json(Value::Null),
        Value::Array(items) if declared.number => Seen::Json(Value::Array(
            items
                .iter()
                .map(|item| number_value(js_number_of(item)))
                .collect(),
        )),
        _ if declared.number => Seen::Number(js_number_of(value)),
        _ => Seen::Json(value.clone()),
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
    match seen {
        Seen::Json(Value::String(s)) => Some(s),
        _ => None,
    }
}

#[allow(clippy::cast_precision_loss)] // the bounds the DTOs name are small
fn passes(test: Test, seen: &Seen) -> bool {
    match test {
        Test::IsString => as_text(seen).is_some(),
        Test::NotEmpty => {
            !matches!(seen, Seen::Missing | Seen::Json(Value::Null)) && as_text(seen) != Some("")
        }
        Test::MaxLength(max) => as_text(seen).is_some_and(|s| validator_length(s) <= max),
        Test::IsIn(allowed) => as_text(seen).is_some_and(|s| allowed.contains(&s)),
        Test::Uuid => as_text(seen).is_some_and(is_uuid),
        Test::Int => as_number(seen).is_some_and(|n| n.is_finite() && n.fract() == 0.0),
        Test::Min(low) => as_number(seen).is_some_and(|n| n >= low as f64),
        Test::Max(high) => as_number(seen).is_some_and(|n| n <= high as f64),
    }
}

fn sentence(name: &str, check: &Check) -> String {
    if let Some(message) = check.message {
        return message.to_owned();
    }
    match check.test {
        Test::IsString => format!("{name} must be a string"),
        Test::NotEmpty => format!("{name} should not be empty"),
        Test::MaxLength(max) => format!("{name} must be shorter than or equal to {max} characters"),
        Test::IsIn(allowed) => format!(
            "{name} must be one of the following values: {}",
            allowed.join(", ")
        ),
        Test::Uuid => format!("{name} must be a UUID"),
        Test::Int => format!("{name} must be an integer number"),
        Test::Min(low) => format!("{name} must not be less than {low}"),
        Test::Max(high) => format!("{name} must not be greater than {high}"),
    }
}

/// Judges one field. `raw` is `None` when the body did not mention it. On success, the value the
/// handler sees (trimmed, read as a number), or `None` when it stays absent.
///
/// # Errors
///
/// [`ApiError::Invalid`] with the sentence of the first constraint that fails.
pub fn judge(
    name: &str,
    raw: Option<&Value>,
    declared: &Declared<'_>,
) -> Result<Option<Value>, ApiError> {
    if declared.optional && raw.is_none_or(Value::is_null) {
        return Ok(raw.cloned());
    }
    let seen = transform(raw, declared);
    if let Some(failed) = declared
        .checks
        .iter()
        .rev()
        .find(|c| !passes(c.test, &seen))
    {
        return Err(ApiError::invalid(sentence(name, failed)));
    }
    Ok(match seen {
        Seen::Missing => None,
        Seen::Json(value) => Some(value),
        Seen::Number(n) => Some(number_value(n)),
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const TITLE: Declared<'static> = Declared {
        optional: false,
        trim: true,
        number: false,
        checks: &[
            Check::said(Test::IsString, "Give it a title."),
            Check::said(Test::NotEmpty, "Give it a title."),
            Check::said(Test::MaxLength(5), "Keep it short."),
        ],
    };
    const COPIES: Declared<'static> = Declared {
        optional: true,
        trim: false,
        number: true,
        checks: &[
            Check::said(Test::Int, "Whole."),
            Check::said(Test::Min(1), "At least one."),
            Check::said(Test::Max(10), "At most ten."),
        ],
    };

    fn said(declared: &Declared<'_>, raw: Option<&Value>) -> String {
        judge("f", raw, declared).unwrap_err().to_string()
    }

    #[test]
    fn the_last_constraint_written_is_judged_first() {
        assert_eq!(said(&TITLE, None), "Keep it short.");
        assert_eq!(said(&TITLE, Some(&json!(5))), "Keep it short.");
        assert_eq!(said(&TITLE, Some(&json!("   "))), "Give it a title.");
        assert_eq!(said(&COPIES, Some(&json!("abc"))), "At most ten.");
        assert_eq!(said(&COPIES, Some(&json!(0))), "At least one.");
        assert_eq!(said(&COPIES, Some(&json!("2.5"))), "Whole.");
        assert_eq!(said(&COPIES, Some(&json!("-Infinity"))), "At least one.");
        assert_eq!(said(&COPIES, Some(&json!([2]))), "At most ten.");
    }

    #[test]
    fn what_passes_is_trimmed_and_read_as_a_number() {
        assert_eq!(
            judge("f", Some(&json!("  ab ")), &TITLE).unwrap(),
            Some(json!("ab"))
        );
        assert_eq!(
            judge("f", Some(&json!(" 7 ")), &COPIES).unwrap(),
            Some(json!(7))
        );
        assert_eq!(
            judge("f", Some(&json!(true)), &COPIES).unwrap(),
            Some(json!(1))
        );
        assert_eq!(judge("f", None, &COPIES).unwrap(), None);
        assert_eq!(
            judge("f", Some(&Value::Null), &COPIES).unwrap(),
            Some(Value::Null)
        );
    }

    #[test]
    fn default_sentences_name_the_field() {
        let checks = [Check::new(Test::Uuid), Check::new(Test::IsIn(&["a", "b"]))];
        let declared = Declared {
            optional: true,
            trim: false,
            number: false,
            checks: &checks,
        };
        assert_eq!(
            said(&declared, Some(&json!("c"))),
            "f must be one of the following values: a, b"
        );
        assert_eq!(said(&declared, Some(&json!("a"))), "f must be a UUID");
        assert_eq!(validator_length("❤\u{fe0f}😀a"), 3);
    }
}
