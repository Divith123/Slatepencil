//! The decorators the payroll request classes carried beyond the ones `http::declared` knows, and
//! the nested lists (`@ValidateNested({ each: true })`) of salary lines, grants, marks and shift days.
//!
//! The pipe judged a property's own constraints from the last written to the first, then looked
//! into the nested objects, and reported the first sentence it found; a property with a failing
//! constraint is never looked into. `tests/parity/finance/payroll_dto.rs` holds this to the legacy pipe.

use api_contract::ApiError;
use domain_core::calendar::is_clock;
use serde_json::{Map, Value};

use crate::http::{Check, Declared, judge};

/// One decorator.
#[derive(Debug, Clone, Copy)]
pub(in crate::payroll) enum Local {
    /// A decorator `http::declared` already reproduces.
    Check(Check),
    /// `@IsIsoDate()`: text shaped `YYYY-MM-DD`, whether or not it is a real day.
    IsoDate,
    /// `@IsClockTime()`: a time of day written `HH:MM`.
    Clock,
    /// `@IsBoolean({ message })`.
    Bool(&'static str),
    /// `@IsArray({ message })`; `None` keeps `class-validator`'s own sentence.
    Array(Option<&'static str>),
    /// `@ArrayMaxSize(n, { message })`.
    ArrayMax(usize, &'static str),
}

/// A property as its class declared it.
#[derive(Debug, Clone, Copy)]
pub(in crate::payroll) struct Prop {
    pub(in crate::payroll) optional: bool,
    pub(in crate::payroll) trim: bool,
    pub(in crate::payroll) number: bool,
    /// The decorators in the order they are written, top to bottom.
    pub(in crate::payroll) checks: &'static [Local],
    /// `@ValidateNested({ each: true })`: the class of each entry.
    pub(in crate::payroll) nested: Option<&'static [(&'static str, Prop)]>,
}

impl Prop {
    /// A required property.
    pub(in crate::payroll) const fn required(checks: &'static [Local]) -> Self {
        Self {
            optional: false,
            trim: false,
            number: false,
            checks,
            nested: None,
        }
    }

    /// An `@IsOptional()` property.
    pub(in crate::payroll) const fn optional(checks: &'static [Local]) -> Self {
        Self {
            optional: true,
            ..Self::required(checks)
        }
    }

    /// With `@Trim()`.
    pub(in crate::payroll) const fn trimmed(self) -> Self {
        Self { trim: true, ..self }
    }

    pub(in crate::payroll) const fn numeric(self) -> Self {
        Self {
            number: true,
            ..self
        }
    }

    /// With `@ValidateNested({ each: true })` over this class.
    pub(in crate::payroll) const fn of(self, class: &'static [(&'static str, Prop)]) -> Self {
        Self {
            nested: Some(class),
            ..self
        }
    }
}

const DATE_SAID: &str = "Use a date written as YYYY-MM-DD.";
const CLOCK_SAID: &str = "Use a time written as HH:MM.";

fn is_iso_shape(text: &str) -> bool {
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

fn passes(local: &Local, name: &str, value: Option<&Value>) -> Result<(), ApiError> {
    let text = value.and_then(Value::as_str);
    match local {
        Local::Check(check) => {
            judge(
                name,
                value,
                &Declared {
                    optional: false,
                    trim: false,
                    number: false,
                    checks: std::slice::from_ref(check),
                },
            )?;
            Ok(())
        }
        Local::IsoDate if text.is_some_and(is_iso_shape) => Ok(()),
        Local::IsoDate => Err(ApiError::invalid(DATE_SAID)),
        Local::Clock if text.is_some_and(is_clock) => Ok(()),
        Local::Clock => Err(ApiError::invalid(CLOCK_SAID)),
        Local::Bool(_) if matches!(value, Some(Value::Bool(_))) => Ok(()),
        Local::Array(_) if matches!(value, Some(Value::Array(_))) => Ok(()),
        Local::Array(said) => Err(ApiError::invalid(
            said.map_or_else(|| format!("{name} must be an array"), str::to_owned),
        )),
        Local::ArrayMax(max, _) if matches!(value, Some(Value::Array(items)) if items.len() <= *max) => {
            Ok(())
        }
        Local::Bool(said) | Local::ArrayMax(_, said) => Err(ApiError::invalid(*said)),
    }
}

/// An entry of a nested list: an object judged by the class, or a list of such (the transformer
/// reads lists inside lists), and anything else is refused.
fn entry(name: &str, value: &Value, class: &[(&str, Prop)]) -> Result<Value, ApiError> {
    match value {
        Value::Object(map) => fields(map, class).map(Value::Object),
        Value::Array(items) => items
            .iter()
            .map(|item| entry(name, item, class))
            .collect::<Result<Vec<_>, _>>()
            .map(Value::Array),
        _ => Err(ApiError::invalid(format!(
            "each value in nested property {name} must be either object or array"
        ))),
    }
}

/// Judges one property. `Ok(None)` when it stays absent.
///
/// # Errors
///
/// The sentence of the first decorator that fails.
pub(in crate::payroll) fn property(
    name: &str,
    raw: Option<&Value>,
    declared: &Prop,
) -> Result<Option<Value>, ApiError> {
    if declared.optional && raw.is_none_or(Value::is_null) {
        return Ok(raw.cloned());
    }
    if declared.number {
        // A number read from text may be infinite, which JSON cannot hold: let one judgement see it.
        let checks: Vec<Check> = declared
            .checks
            .iter()
            .filter_map(|local| match local {
                Local::Check(check) => Some(*check),
                _ => None,
            })
            .collect();
        return judge(
            name,
            raw,
            &Declared {
                optional: false,
                trim: false,
                number: true,
                checks: &checks,
            },
        );
    }
    let seen = judge(
        name,
        raw,
        &Declared {
            optional: false,
            trim: declared.trim,
            number: false,
            checks: &[],
        },
    )?;
    for local in declared.checks.iter().rev() {
        passes(local, name, seen.as_ref())?;
    }
    match (declared.nested, seen) {
        (Some(class), Some(value)) => Ok(Some(entry(name, &value, class)?)),
        (_, seen) => Ok(seen),
    }
}

/// The declared fields of an object, in the order the class declares them; the rest are dropped.
fn fields(
    object: &Map<String, Value>,
    class: &[(&str, Prop)],
) -> Result<Map<String, Value>, ApiError> {
    let mut kept = Map::new();
    for (name, declared) in class {
        if let Some(value) = property(name, object.get(*name), declared)? {
            kept.insert((*name).to_owned(), value);
        }
    }
    Ok(kept)
}

/// A request body or query judged by its class. A `null` body is an empty one; another body that
/// is not an object is refused once the class has had its say about an empty one.
///
/// # Errors
///
/// The first sentence the class gives.
pub(in crate::payroll) fn object(
    body: &Value,
    class: &[(&str, Prop)],
) -> Result<Map<String, Value>, ApiError> {
    let empty = Map::new();
    match body {
        Value::Null => fields(&empty, class),
        Value::Object(map) => fields(map, class),
        _ => {
            fields(&empty, class)?;
            Err(ApiError::invalid("Validation failed (object is expected)"))
        }
    }
}
