//! The rollover plan's request body, judged as `rollover.dto.ts` declared it, nested classes and all.
//! `tests/parity/academic/rollover_dto.rs` holds it to the legacy pipe on seeded input.

use api_contract::ApiError;
use serde_json::Value;

use crate::{
    fees::{
        Kept,
        request::kit::{Spec, check_all},
    },
    http::{Check, Declared, Test},
};

const MISSING: &str = "A move is missing the group it is for, or where it goes.";
const ELSEWHERE: &str = "A group is sent somewhere that is not a place, staying put or leaving.";
const ASIDE: &str = "{A person} set aside needs to stay or to leave.";

const TO_YEAR: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: false,
    checks: &[Check::new(Test::IsString), Check::new(Test::MaxLength(64))],
};
const CONFIRM: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: false,
    checks: &[Check::new(Test::IsString), Check::new(Test::MaxLength(80))],
};
const MOVE_CLASS: Declared<'static> = Declared {
    optional: false,
    trim: false,
    number: false,
    checks: &[
        Check::said(Test::IsString, MISSING),
        Check::new(Test::MaxLength(64)),
    ],
};
const SECTION: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: false,
    checks: &[Check::new(Test::IsString), Check::new(Test::MaxLength(64))],
};
const KIND: Declared<'static> = Declared {
    optional: false,
    trim: false,
    number: false,
    checks: &[Check::said(
        Test::IsIn(&["move", "repeat", "graduate"]),
        ELSEWHERE,
    )],
};
const STUDENT: Declared<'static> = Declared {
    optional: false,
    trim: false,
    number: false,
    checks: &[
        Check::said(Test::IsString, ASIDE),
        Check::new(Test::MaxLength(64)),
    ],
};
const ACTION: Declared<'static> = Declared {
    optional: false,
    trim: false,
    number: false,
    checks: &[Check::said(Test::IsIn(&["repeat", "leave"]), ASIDE)],
};

const DESTINATION: [(&str, Spec); 3] = [
    ("kind", Spec::Declared(&KIND)),
    ("classId", Spec::Declared(&SECTION)),
    ("sectionId", Spec::Blank(&SECTION)),
];
const MOVE: [(&str, Spec); 3] = [
    ("classId", Spec::Declared(&MOVE_CLASS)),
    ("sectionId", Spec::Blank(&SECTION)),
    ("to", Spec::Custom(destination)),
];
const EXCEPTION: [(&str, Spec); 2] = [
    ("studentId", Spec::Declared(&STUDENT)),
    ("action", Spec::Declared(&ACTION)),
];
const PLAN: [(&str, Spec); 4] = [
    ("toYearId", Spec::Declared(&TO_YEAR)),
    ("moves", Spec::Custom(moves)),
    ("exceptions", Spec::Custom(exceptions)),
    ("confirm", Spec::Declared(&CONFIRM)),
];

/// `@IsObject(message) @ValidateNested() @Type(() => DestinationBody)`.
fn destination(_: &str, raw: Option<&Value>) -> Result<Option<Value>, ApiError> {
    match raw {
        Some(object @ Value::Object(_)) => Ok(Some(check_all(object, &DESTINATION)?.into_value())),
        _ => Err(ApiError::invalid(MISSING)),
    }
}

/// Validates every entry of a list of nested objects, a list inside the list being read the same
/// way, as `class-validator` does. An entry that is not an object says so in its own words.
fn nested(name: &str, items: &[Value], rules: &[(&str, Spec)]) -> Result<Vec<Value>, ApiError> {
    items
        .iter()
        .map(|item| match item {
            Value::Array(inner) => nested(name, inner, rules).map(Value::Array),
            Value::Object(_) => Ok(check_all(item, rules)?.into_value()),
            _ => Err(ApiError::invalid(format!(
                "each value in nested property {name} must be either object or array"
            ))),
        })
        .collect()
}

/// `@IsArray(message) @ArrayMaxSize(max) @ValidateNested({ each: true })`: the size is judged first,
/// and a value that is not a list fails it too.
fn list(
    name: &str,
    raw: &Value,
    max: usize,
    rules: &[(&str, Spec)],
) -> Result<Option<Value>, ApiError> {
    match raw {
        Value::Array(items) if items.len() <= max => {
            Ok(Some(Value::Array(nested(name, items, rules)?)))
        }
        _ => Err(ApiError::invalid(format!(
            "{name} must contain no more than {max} elements"
        ))),
    }
}

fn moves(name: &str, raw: Option<&Value>) -> Result<Option<Value>, ApiError> {
    list(name, raw.unwrap_or(&Value::Null), 2000, &MOVE)
}

fn exceptions(name: &str, raw: Option<&Value>) -> Result<Option<Value>, ApiError> {
    match raw {
        None => Ok(None),
        Some(Value::Null) => Ok(Some(Value::Null)),
        Some(other) => list(name, other, 5000, &EXCEPTION),
    }
}

/// The plan for moving every student into the next academic year (`RolloverBody`).
///
/// # Errors
///
/// The sentence of the first field, inside the moves and the students set aside as well, that is
/// wrong.
pub fn rollover_body(body: &Value) -> Result<Kept, ApiError> {
    check_all(body, &PLAN)
}
