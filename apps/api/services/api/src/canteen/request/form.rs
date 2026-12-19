//! Request fields the shared checks in [`crate::http`] do not cover: booleans, dates, clock times
//! and lists, judged the way the legacy validation pipe judged them. The canteen and the cards use
//! it; `tests/parity/campus/canteen_dto.rs` and `tests/parity/campus/cards_dto.rs` hold it to the legacy pipe.

use api_contract::ApiError;
use domain_core::calendar::is_clock;
use serde_json::{Map, Value};

use crate::http::{Check, Declared, Field, LIMIT, OFFSET, is_uuid, judge};

/// What a list field may be tested for. Each is a `class-validator` decorator.
#[derive(Debug, Clone, Copy)]
pub enum ListTest {
    /// `@IsArray()`.
    IsArray,
    /// `@ArrayMaxSize(n)`.
    MaxSize(usize),
    /// `@ArrayNotEmpty()`.
    NotEmpty,
    /// `@IsIn(values, { each: true })`.
    EachIn(&'static [&'static str]),
    /// `@IsUUID("all", { each: true })`.
    EachUuid,
}

/// A list test and the sentence the DTO gave it; `None` keeps `class-validator`'s own.
#[derive(Debug, Clone, Copy)]
pub struct ListCheck {
    /// What is tested.
    pub test: ListTest,
    /// The sentence when it fails.
    pub message: Option<&'static str>,
}

impl ListCheck {
    /// A constraint with `class-validator`'s own sentence.
    #[must_use]
    pub const fn new(test: ListTest) -> Self {
        Self {
            test,
            message: None,
        }
    }

    /// A constraint with the DTO's sentence.
    #[must_use]
    pub const fn said(test: ListTest, message: &'static str) -> Self {
        Self {
            test,
            message: Some(message),
        }
    }
}

/// A list field: its decorators in the order they are written, top to bottom.
#[derive(Debug, Clone, Copy)]
pub struct List {
    /// `@IsOptional()`.
    pub optional: bool,
    /// The decorators in the order they are written.
    pub checks: &'static [ListCheck],
    /// `@ValidateNested({ each: true })`: what each entry must hold once the list itself is fine.
    pub nested: Option<&'static [(&'static str, Judge)]>,
}

/// A field as the DTO declared it.
#[derive(Debug, Clone, Copy)]
pub enum Judge {
    /// Text and numbers, judged by the shared decorators.
    Declared(&'static Declared<'static>),
    /// `@IsBoolean()`, with the DTO's sentence if it gave one.
    Boolean {
        /// `@IsOptional()`.
        optional: bool,
        /// The DTO's sentence.
        message: Option<&'static str>,
    },
    /// `@IsIsoDate(message)`: a date written `YYYY-MM-DD` (whether it is a real day is another
    /// question).
    Date {
        /// `@IsOptional()`.
        optional: bool,
        /// `@BlankIsAbsent()`: an empty string is the same as not sending it.
        blank_is_absent: bool,
        /// The DTO's sentence.
        message: &'static str,
    },
    /// `@IsClockTime()`: a time written `HH:MM`.
    Clock {
        /// `@IsOptional()`.
        optional: bool,
        /// `@BlankIsAbsent()`.
        blank_is_absent: bool,
    },
    /// A list.
    List(List),
}

/// A body that passed: only the declared fields, with numbers read.
#[derive(Debug, Clone, Default)]
pub struct Kept(Map<String, Value>);

impl Kept {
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

    /// The boolean of a field.
    #[must_use]
    pub fn boolean(&self, name: &str) -> Option<bool> {
        self.0.get(name).and_then(Value::as_bool)
    }

    /// The list of a field.
    #[must_use]
    pub fn list(&self, name: &str) -> Option<&Vec<Value>> {
        self.0.get(name).and_then(Value::as_array)
    }

    /// The strings of a list field, empty when it was not sent.
    #[must_use]
    pub fn strings(&self, name: &str) -> Vec<String> {
        self.list(name).map_or_default(|items| {
            items
                .iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
    }

    /// The kept fields as an object.
    #[must_use]
    pub fn into_value(self) -> Value {
        Value::Object(self.0)
    }
}

fn is_iso_date(text: &str) -> bool {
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

fn passes_list(test: ListTest, raw: Option<&Value>) -> bool {
    let each = |ok: &dyn Fn(&Value) -> bool| match raw {
        Some(Value::Array(items)) => items.iter().all(ok),
        Some(other) => ok(other),
        None => false,
    };
    match test {
        ListTest::IsArray => matches!(raw, Some(Value::Array(_))),
        ListTest::MaxSize(max) => matches!(raw, Some(Value::Array(items)) if items.len() <= max),
        ListTest::NotEmpty => matches!(raw, Some(Value::Array(items)) if !items.is_empty()),
        ListTest::EachIn(allowed) => each(&|v| v.as_str().is_some_and(|s| allowed.contains(&s))),
        ListTest::EachUuid => each(&|v| v.as_str().is_some_and(is_uuid)),
    }
}

fn list_sentence(name: &str, check: &ListCheck) -> String {
    if let Some(message) = check.message {
        return message.to_owned();
    }
    match check.test {
        ListTest::IsArray => format!("{name} must be an array"),
        ListTest::MaxSize(max) => format!("{name} must contain no more than {max} elements"),
        ListTest::NotEmpty => format!("{name} should not be empty"),
        ListTest::EachIn(allowed) => format!(
            "each value in {name} must be one of the following values: {}",
            allowed.join(", ")
        ),
        ListTest::EachUuid => format!("each value in {name} must be a UUID"),
    }
}

/// The nested object a list holds, judged by its own fields. A list inside the list is not
/// looked into: the legacy pipe let it through unjudged.
fn judge_entry(name: &str, entry: &Value, rules: &[(&str, Judge)]) -> Result<Value, ApiError> {
    match entry {
        Value::Object(map) => check_object(map, rules).map(Kept::into_value),
        Value::Array(_) => Ok(entry.clone()),
        _ => Err(ApiError::invalid(format!(
            "each value in nested property {name} must be either object or array"
        ))),
    }
}

fn judge_list(name: &str, raw: Option<&Value>, list: &List) -> Result<Option<Value>, ApiError> {
    if list.optional && raw.is_none_or(Value::is_null) {
        return Ok(raw.cloned());
    }
    if let Some(failed) = list.checks.iter().rev().find(|c| !passes_list(c.test, raw)) {
        return Err(ApiError::invalid(list_sentence(name, failed)));
    }
    let (Some(rules), Some(Value::Array(items))) = (list.nested, raw) else {
        return Ok(raw.cloned());
    };
    items
        .iter()
        .map(|entry| judge_entry(name, entry, rules))
        .collect::<Result<Vec<_>, _>>()
        .map(|kept| Some(Value::Array(kept)))
}

fn judge_one(name: &str, rule: Judge, raw: Option<&Value>) -> Result<Option<Value>, ApiError> {
    match rule {
        Judge::Declared(declared) => judge(name, raw, declared),
        Judge::Boolean { optional, message } => {
            if optional && raw.is_none_or(Value::is_null) {
                return Ok(raw.cloned());
            }
            match raw {
                Some(Value::Bool(_)) => Ok(raw.cloned()),
                _ => Err(ApiError::invalid(message.map_or_else(
                    || format!("{name} must be a boolean value"),
                    str::to_owned,
                ))),
            }
        }
        Judge::Date {
            optional,
            blank_is_absent,
            message,
        } => {
            let raw = raw.filter(|v| !(blank_is_absent && v.as_str() == Some("")));
            if optional && raw.is_none_or(Value::is_null) {
                return Ok(raw.cloned());
            }
            match raw {
                Some(Value::String(text)) if is_iso_date(text) => Ok(raw.cloned()),
                _ => Err(ApiError::invalid(message)),
            }
        }
        Judge::Clock {
            optional,
            blank_is_absent,
        } => {
            let raw = raw.filter(|v| !(blank_is_absent && v.as_str() == Some("")));
            if optional && raw.is_none_or(Value::is_null) {
                return Ok(raw.cloned());
            }
            match raw {
                Some(Value::String(text)) if is_clock(text) => Ok(raw.cloned()),
                _ => Err(ApiError::invalid("Use a time written as HH:MM.")),
            }
        }
        Judge::List(list) => judge_list(name, raw, &list),
    }
}

fn check_object(object: &Map<String, Value>, rules: &[(&str, Judge)]) -> Result<Kept, ApiError> {
    let mut kept = Map::new();
    for (name, rule) in rules {
        if let Some(value) = judge_one(name, *rule, object.get(*name))? {
            kept.insert((*name).to_owned(), value);
        }
    }
    Ok(Kept(kept))
}

/// Checks `body` against the declared fields in the order the pipe judged them: a class's own
/// fields first, then the ones it inherits, the oldest ancestor's first. Fields not declared are
/// dropped. A `null` body is an empty one; any other body that is not an object is judged as an
/// empty one and, if that passes, refused as not being an object.
///
/// # Errors
///
/// [`ApiError::Invalid`] with the first failing field's sentence.
pub fn check(body: &Value, rules: &[(&str, Judge)]) -> Result<Kept, ApiError> {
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

/// The fields of `PageQueryDto`, for a list's query rules (after its own fields).
pub const PAGE: [(&str, Judge); 2] = [
    ("limit", Judge::Declared(&LIMIT)),
    ("offset", Judge::Declared(&OFFSET)),
];

/// `@IsOptional()` and these decorators, written top to bottom.
#[must_use]
pub const fn optional(checks: &'static [Check]) -> Declared<'static> {
    Declared {
        optional: true,
        trim: false,
        number: false,
        checks,
    }
}

/// `@IsOptional() @Trim()` and these decorators.
#[must_use]
pub const fn trimmed(checks: &'static [Check]) -> Declared<'static> {
    Declared {
        optional: true,
        trim: true,
        number: false,
        checks,
    }
}

/// These decorators on a field that must be sent.
#[must_use]
pub const fn required(checks: &'static [Check]) -> Declared<'static> {
    Declared {
        optional: false,
        trim: false,
        number: false,
        checks,
    }
}

/// `@Trim()` and these decorators on a field that must be sent.
#[must_use]
pub const fn required_trimmed(checks: &'static [Check]) -> Declared<'static> {
    Declared {
        optional: false,
        trim: true,
        number: false,
        checks,
    }
}

/// `@Type(() => Number)` and these decorators.
#[must_use]
pub const fn number(optional: bool, checks: &'static [Check]) -> Declared<'static> {
    Declared {
        optional,
        trim: false,
        number: true,
        checks,
    }
}

/// What every date field says when it is not written `YYYY-MM-DD`.
pub const DATE_SAID: &str = "Use a date written as YYYY-MM-DD.";

/// The `day` a query named, when it names a day that exists. The legacy passed any text written
/// `YYYY-MM-DD` to the database, which answered a day like `2026-13-45` with a 500; here it is the
/// DTO's own sentence.
///
/// # Errors
///
/// "Use a date written as YYYY-MM-DD." for a date that is not a day.
pub fn real_day(kept: &Kept) -> Result<Option<&str>, ApiError> {
    match kept.text("day") {
        None => Ok(None),
        Some(day) if domain_core::calendar::is_day(day) => Ok(Some(day)),
        Some(_) => Err(ApiError::invalid(DATE_SAID)),
    }
}

#[cfg(test)]
#[path = "form_tests.rs"]
mod tests;
