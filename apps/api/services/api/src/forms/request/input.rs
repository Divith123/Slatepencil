//! The forms bodies and query strings, judged as `forms.dto.ts` declared them. The decorators the
//! shared `Declared` machinery does not carry (`@IsBoolean`, `@IsArray`, `@IsObject`) are judged
//! here, in the same order and with the same sentences. `tests/parity/comms/forms_dto.rs` holds all of
//! it to the legacy pipe on seeded input.

use api_contract::ApiError;
use domain_operations::forms::{FormKind, limits};
use serde_json::{Map, Value};

use crate::http::{Check, Declared, Test, is_uuid, judge};

const KINDS: [&str; 4] = ["form", "survey", "poll", "consent"];

const fn text(checks: &'static [Check]) -> Declared<'static> {
    Declared {
        optional: true,
        trim: true,
        number: false,
        checks,
    }
}

const NAME: Declared<'static> = text(&[
    Check::new(Test::IsString),
    Check::new(Test::MaxLength(limits::NAME * 2)),
]);
const DESCRIPTION: Declared<'static> = text(&[
    Check::new(Test::IsString),
    Check::new(Test::MaxLength(limits::DESCRIPTION * 2)),
]);
const PURPOSE: Declared<'static> = text(&[
    Check::new(Test::IsString),
    Check::new(Test::MaxLength(limits::PURPOSE * 2)),
]);
const CONSENT_TEXT: Declared<'static> = text(&[
    Check::new(Test::IsString),
    Check::new(Test::MaxLength(limits::CONSENT_TEXT * 2)),
]);
const KIND: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: false,
    checks: &[Check::said(
        Test::IsIn(&KINDS),
        "Choose a form, a survey, a poll or a consent form.",
    )],
};
const RETENTION: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: true,
    checks: &[
        Check::said(
            Test::Int,
            "Enter the days to keep answers as a whole number.",
        ),
        Check::new(Test::Min(1)),
        Check::new(Test::Max(limits::RETENTION_MAX)),
    ],
};

/// What a form body said; a part not mentioned is left as it is.
#[derive(Debug, Default)]
#[allow(clippy::option_option)]
pub(in crate::forms) struct FormPatch {
    pub(in crate::forms) name: Option<String>,
    pub(in crate::forms) description: Option<String>,
    pub(in crate::forms) kind: Option<FormKind>,
    pub(in crate::forms) purpose: Option<String>,
    pub(in crate::forms) anonymous: Option<bool>,
    pub(in crate::forms) allow_change: Option<bool>,
    pub(in crate::forms) consent_text: Option<String>,
    pub(in crate::forms) retention_days: Option<i64>,
    /// `Some(None)` clears the last day.
    pub(in crate::forms) closes_on: Option<Option<String>>,
    pub(in crate::forms) all_classes: Option<bool>,
    pub(in crate::forms) class_ids: Option<Vec<String>>,
    pub(in crate::forms) reviewer_ids: Option<Vec<String>>,
    pub(in crate::forms) questions: Option<Vec<Value>>,
    /// The body named `classIds` (even as `null`).
    pub(in crate::forms) names_classes: bool,
    /// The body named `reviewerIds` (even as `null`).
    pub(in crate::forms) names_reviewers: bool,
}

fn present(raw: Option<&Value>) -> Option<&Value> {
    raw.filter(|v| !v.is_null())
}

/// `@IsOptional() @IsBoolean()`.
fn boolean(name: &str, raw: Option<&Value>) -> Result<Option<Value>, ApiError> {
    match raw {
        None | Some(Value::Null | Value::Bool(_)) => Ok(raw.cloned()),
        Some(_) => Err(ApiError::invalid(format!("{name} must be a boolean value"))),
    }
}

/// `@IsOptional() @IsArray() @ArrayMaxSize(max) @IsXxx({ each: true, message })`: the last
/// decorator first.
fn list(
    name: &str,
    raw: Option<&Value>,
    max: usize,
    each_ok: impl Fn(&Value) -> bool,
    said: &str,
) -> Result<Option<Value>, ApiError> {
    let Some(value) = present(raw) else {
        return Ok(raw.cloned());
    };
    let entries_ok = match value {
        Value::Array(items) => items.iter().all(&each_ok),
        other => each_ok(other),
    };
    if !entries_ok {
        return Err(ApiError::invalid(said));
    }
    match value {
        Value::Array(items) if items.len() <= max => Ok(Some(value.clone())),
        _ => Err(ApiError::invalid(format!(
            "{name} must contain no more than {max} elements"
        ))),
    }
}

/// `@IsOptional() @ValidateIf(not null) @IsIsoDate(...)`.
fn closes_on(raw: Option<&Value>) -> Result<Option<Value>, ApiError> {
    match raw {
        None | Some(Value::Null) => Ok(raw.cloned()),
        Some(Value::String(day))
            if day.len() == 10
                && day.bytes().enumerate().all(|(i, c)| {
                    if matches!(i, 4 | 7) {
                        c == b'-'
                    } else {
                        c.is_ascii_digit()
                    }
                }) =>
        {
            Ok(raw.cloned())
        }
        Some(_) => Err(ApiError::invalid("Choose the last day it takes answers.")),
    }
}

/// Parses a body that must be an object: `null` is an empty one, and any other body is judged as
/// an empty one and, if that passes, refused as not being an object.
fn with_object<T>(
    body: &Value,
    parse: fn(&Map<String, Value>) -> Result<T, ApiError>,
) -> Result<T, ApiError> {
    match body {
        Value::Object(map) => parse(map),
        Value::Null => parse(&Map::new()),
        _ => {
            parse(&Map::new())?;
            Err(ApiError::invalid("Validation failed (object is expected)"))
        }
    }
}

fn parse_form(map: &Map<String, Value>) -> Result<Map<String, Value>, ApiError> {
    let get = |name: &str| map.get(name);
    let each_uuid = |v: &Value| v.as_str().is_some_and(is_uuid);
    let mut kept = Map::new();
    let mut keep = |name: &str, value: Option<Value>| {
        if let Some(value) = value {
            kept.insert(name.to_owned(), value);
        }
    };
    keep("name", judge("name", get("name"), &NAME)?);
    keep(
        "description",
        judge("description", get("description"), &DESCRIPTION)?,
    );
    keep("kind", judge("kind", get("kind"), &KIND)?);
    keep("purpose", judge("purpose", get("purpose"), &PURPOSE)?);
    keep("anonymous", boolean("anonymous", get("anonymous"))?);
    keep("allowChange", boolean("allowChange", get("allowChange"))?);
    keep(
        "consentText",
        judge("consentText", get("consentText"), &CONSENT_TEXT)?,
    );
    keep(
        "retentionDays",
        judge("retentionDays", get("retentionDays"), &RETENTION)?,
    );
    keep("closesOn", closes_on(get("closesOn"))?);
    keep("allClasses", boolean("allClasses", get("allClasses"))?);
    keep(
        "classIds",
        list(
            "classIds",
            get("classIds"),
            limits::CLASSES * 2,
            each_uuid,
            "One of those groups was not found.",
        )?,
    );
    keep(
        "reviewerIds",
        list(
            "reviewerIds",
            get("reviewerIds"),
            limits::REVIEWERS * 2,
            each_uuid,
            "One of those people was not found.",
        )?,
    );
    keep(
        "questions",
        list(
            "questions",
            get("questions"),
            limits::QUESTIONS * 2,
            Value::is_object,
            "A question was not written as a question.",
        )?,
    );
    Ok(kept)
}

/// The fields of a form body that passed, as the legacy validation pipe kept them. A body that is
/// not an object is judged as an empty one.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn form_kept(body: &Value) -> Result<Value, ApiError> {
    with_object(body, parse_form).map(Value::Object)
}

fn strings(value: Option<&Value>) -> Option<Vec<String>> {
    present(value)?.as_array().map(|items| {
        items
            .iter()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect()
    })
}

impl FormPatch {
    fn from_kept(kept: &Map<String, Value>) -> Self {
        let text = |name: &str| present(kept.get(name))?.as_str().map(str::to_owned);
        Self {
            name: text("name"),
            description: text("description"),
            kind: text("kind").and_then(|k| FormKind::parse(&k)),
            purpose: text("purpose"),
            anonymous: present(kept.get("anonymous")).and_then(Value::as_bool),
            allow_change: present(kept.get("allowChange")).and_then(Value::as_bool),
            consent_text: text("consentText"),
            retention_days: present(kept.get("retentionDays")).and_then(Value::as_i64),
            closes_on: kept.get("closesOn").map(|v| v.as_str().map(str::to_owned)),
            all_classes: present(kept.get("allClasses")).and_then(Value::as_bool),
            class_ids: strings(kept.get("classIds")),
            reviewer_ids: strings(kept.get("reviewerIds")),
            questions: present(kept.get("questions")).and_then(|v| v.as_array().cloned()),
            names_classes: kept.contains_key("classIds"),
            names_reviewers: kept.contains_key("reviewerIds"),
        }
    }
}

/// A form as it is written (`FormBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(in crate::forms) fn form_body(body: &Value) -> Result<FormPatch, ApiError> {
    with_object(body, |map| {
        parse_form(map).map(|kept| FormPatch::from_kept(&kept))
    })
}

/// What a respondent sends (`AnswerBody`).
pub(in crate::forms) struct AnswerPatch {
    pub(in crate::forms) answers: Value,
    /// `None` when consent was not sent (or sent as `null`).
    pub(in crate::forms) consent: Option<bool>,
}

fn parse_answers(map: &Map<String, Value>) -> Result<Map<String, Value>, ApiError> {
    let answers = map
        .get("answers")
        .filter(|v| v.is_object())
        .ok_or_else(|| ApiError::invalid("Send the answers as a list."))?;
    let mut kept = Map::new();
    kept.insert("answers".to_owned(), answers.clone());
    match map.get("consent") {
        None => {}
        Some(value @ (Value::Null | Value::Bool(_))) => {
            kept.insert("consent".to_owned(), value.clone());
        }
        Some(_) => return Err(ApiError::invalid("Say whether you agree.")),
    }
    Ok(kept)
}

/// The fields of an answer body that passed, as the legacy validation pipe kept them.
///
/// # Errors
///
/// "Send the answers as a list." or "Say whether you agree."
pub fn answer_kept(body: &Value) -> Result<Value, ApiError> {
    with_object(body, parse_answers).map(Value::Object)
}

/// The answers a respondent sends.
///
/// # Errors
///
/// "Send the answers as a list." or "Say whether you agree."
pub(in crate::forms) fn answer_body(body: &Value) -> Result<AnswerPatch, ApiError> {
    with_object(body, parse_answers).map(|kept| AnswerPatch {
        answers: kept.get("answers").cloned().unwrap_or(Value::Null),
        consent: kept.get("consent").and_then(Value::as_bool),
    })
}
