//! Reading the bodies of the class endpoints, with the legacy's messages.

use std::collections::HashSet;

use api_contract::ApiError;
use domain_academic::classes::{
    CAPACITY_MAX, CLASS_NAME_MAX, SECTION_NAME_MAX, SECTIONS_PER_CLASS_MAX, Stage, parse_stage,
};
use domain_core::names::{parse_names, split_names};
use serde_json::Value;

const STAGE: &str = "Choose a stage from the list.";
const GROUP_NAME: &str = "Enter {a group} name.";
const SECTION_NAME: &str = "Enter {a section} name.";

/// A class a request asks for.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Item {
    pub(super) name: String,
    pub(super) stage: Option<Stage>,
}

fn names_of<'a>(
    value: &'a Value,
    owned: &'a mut Vec<String>,
    max: usize,
) -> domain_core::names::ParsedNames {
    let items: Vec<&str> = match value {
        Value::String(text) => split_names(text),
        Value::Array(list) => {
            *owned = list
                .iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect();
            owned.iter().map(String::as_str).collect()
        }
        _ => Vec::new(),
    };
    parse_names(&items, max)
}

/// A single name typed into a box.
pub(super) fn one_name(raw: Option<&Value>, max: usize, empty: &str) -> Result<String, ApiError> {
    let text = raw.and_then(Value::as_str);
    let items: Vec<&str> = text.into_iter().collect();
    let parsed = parse_names(&items, max);
    if !parsed.too_long.is_empty() {
        return Err(ApiError::invalid(format!("Use at most {max} characters.")));
    }
    parsed
        .names
        .into_iter()
        .next()
        .ok_or_else(|| ApiError::invalid(empty))
}

fn text_or_texts(value: &Value) -> bool {
    match value {
        Value::String(s) => s.encode_utf16().count() <= 4000,
        Value::Array(list) => {
            list.len() <= 500
                && list
                    .iter()
                    .all(|v| v.as_str().is_some_and(|s| s.encode_utf16().count() <= 400))
        }
        _ => false,
    }
}

/// The class names a create request holds, each with its stage.
pub(super) fn items(body: &Value) -> Result<Vec<Item>, ApiError> {
    for (key, message) in [
        ("names", "Enter at least one {group} name."),
        ("sections", "Enter the {section} names."),
    ] {
        if body
            .get(key)
            .is_some_and(|v| !v.is_null() && !text_or_texts(v))
        {
            return Err(ApiError::invalid(message));
        }
    }
    let fallback = match body.get("stage") {
        None | Some(Value::Null) => None,
        Some(v @ Value::String(s)) if s.encode_utf16().count() <= 40 => {
            parse_stage(v).ok_or_else(|| ApiError::invalid(STAGE))?
        }
        Some(_) => return Err(ApiError::invalid(STAGE)),
    };

    let mut entries: Vec<(Option<Value>, Option<Value>)> = Vec::new();
    if let Some(Value::Array(list)) = body.get("classes") {
        if list.len() > 500 {
            return Err(ApiError::invalid(
                "classes must contain no more than 500 elements",
            ));
        }
        for entry in list {
            let Value::Object(map) = entry else {
                return Err(ApiError::invalid(
                    "each value in nested property classes must be either object or array",
                ));
            };
            entries.push((
                map.get("name").cloned(),
                map.get("stage").filter(|s| !s.is_null()).cloned(),
            ));
        }
    } else {
        let mut owned = Vec::new();
        let parsed = names_of(
            body.get("names").unwrap_or(&Value::Null),
            &mut owned,
            CLASS_NAME_MAX,
        );
        entries.extend(
            parsed
                .names
                .into_iter()
                .map(|n| (Some(Value::String(n)), None)),
        );
    }

    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for (name, stage) in entries {
        let name = one_name(name.as_ref(), CLASS_NAME_MAX, GROUP_NAME)?;
        let stage = match stage {
            None => fallback,
            Some(v) => parse_stage(&v).ok_or_else(|| ApiError::invalid(STAGE))?,
        };
        if seen.insert(name.to_lowercase()) {
            out.push(Item { name, stage });
        }
    }
    Ok(out)
}

/// The section names a create request holds.
pub(super) fn sections(body: &Value) -> Result<Vec<String>, ApiError> {
    let mut owned = Vec::new();
    let value = body.get("sections").unwrap_or(&Value::Null);
    let parsed = names_of(value, &mut owned, SECTION_NAME_MAX);
    if !parsed.too_long.is_empty() {
        return Err(ApiError::invalid(format!(
            "{{Section}} names can have at most {SECTION_NAME_MAX} characters."
        )));
    }
    if parsed.names.len() > SECTIONS_PER_CLASS_MAX {
        return Err(ApiError::invalid(format!(
            "{{A group}} can have at most {SECTIONS_PER_CLASS_MAX} {{section.many}}."
        )));
    }
    Ok(parsed.names)
}

/// A field of an update: left alone, or set to a new value.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) enum Change<T> {
    /// The request did not mention it.
    #[default]
    Keep,
    /// The request gave it this value.
    Set(T),
}

/// What a class update changes.
#[derive(Debug, Default)]
pub(super) struct ClassChanges {
    pub(super) name: Option<String>,
    pub(super) stage: Change<Option<Stage>>,
}

pub(super) fn class_changes(body: &Value) -> Result<ClassChanges, ApiError> {
    let mut changes = ClassChanges::default();
    if let Some(v) = body.get("name") {
        if !(v.is_null() || v.as_str().is_some_and(|s| s.encode_utf16().count() <= 400)) {
            return Err(ApiError::invalid(GROUP_NAME));
        }
        changes.name = Some(one_name(Some(v), CLASS_NAME_MAX, GROUP_NAME)?);
    }
    if let Some(v) = body.get("stage") {
        if !(v.is_null() || v.as_str().is_some_and(|s| s.encode_utf16().count() <= 40)) {
            return Err(ApiError::invalid(STAGE));
        }
        changes.stage = Change::Set(parse_stage(v).ok_or_else(|| ApiError::invalid(STAGE))?);
    }
    Ok(changes)
}

/// The name of a new section.
pub(super) fn section_name(body: &Value) -> Result<String, ApiError> {
    let v = body.get("name");
    if v.is_none_or(|v| v.as_str().is_none_or(|s| s.encode_utf16().count() > 400)) {
        return Err(ApiError::invalid(SECTION_NAME));
    }
    one_name(v, SECTION_NAME_MAX, SECTION_NAME)
}

/// What a section update changes.
#[derive(Debug, Default)]
pub(super) struct SectionChanges {
    pub(super) name: Option<String>,
    pub(super) capacity: Change<Option<u32>>,
    /// `Some(None)` clears the class teacher; `Some(Some(id))` names one (checked by the caller).
    pub(super) teacher: Change<Option<String>>,
}

const MEMBER: &str = "Choose a member of this workspace.";

/// `IsNumberLike`: a finite number, or text of one to twelve digits with an optional decimal part.
fn number_like(v: &Value) -> bool {
    match v {
        Value::Number(_) => true,
        Value::String(s) => {
            let t = s.trim_matches(domain_core::text::is_js_space);
            let (whole, frac) = t
                .split_once(['.', ','])
                .map_or((t, None), |(w, f)| (w, Some(f)));
            let digits = |x: &str, lo: usize, hi: usize| {
                (lo..=hi).contains(&x.len()) && x.bytes().all(|b| b.is_ascii_digit())
            };
            digits(whole, 1, 12) && frac.is_none_or(|f| digits(f, 1, 4))
        }
        _ => false,
    }
}

pub(super) fn section_changes(body: &Value) -> Result<SectionChanges, ApiError> {
    let mut changes = SectionChanges::default();
    let capacity_message =
        format!("Enter a whole number of places from 1 to {CAPACITY_MAX}, or leave it empty.");
    if let Some(v) = body.get("capacity") {
        let blank = v.is_null() || v.as_str() == Some("");
        if !blank && !number_like(v) {
            return Err(ApiError::invalid(capacity_message));
        }
        changes.capacity = Change::Set(
            domain_academic::classes::read_capacity(v)
                .map_err(|()| ApiError::invalid(capacity_message))?,
        );
    }
    if let Some(v) = body.get("name") {
        if !(v.is_null() || v.as_str().is_some_and(|s| s.encode_utf16().count() <= 400)) {
            return Err(ApiError::invalid(SECTION_NAME));
        }
        changes.name = Some(one_name(Some(v), SECTION_NAME_MAX, SECTION_NAME)?);
    }
    match body.get("classTeacherId") {
        None => {}
        Some(Value::Null) => changes.teacher = Change::Set(None),
        Some(Value::String(s)) if s.is_empty() => changes.teacher = Change::Set(None),
        Some(Value::String(s)) if s.encode_utf16().count() <= 64 => {
            changes.teacher = Change::Set(Some(s.clone()));
        }
        Some(_) => return Err(ApiError::invalid(MEMBER)),
    }
    Ok(changes)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn msg(r: Result<impl std::fmt::Debug, ApiError>) -> String {
        r.unwrap_err().to_string()
    }

    #[test]
    fn typed_names_are_split_cleaned_and_deduplicated_with_a_shared_stage() {
        let got =
            items(&json!({"names": "Class 5, class 5;\n Class 6", "stage": "primary"})).unwrap();
        assert_eq!(
            got.iter()
                .map(|i| (i.name.as_str(), i.stage.map(Stage::as_str)))
                .collect::<Vec<_>>(),
            [("Class 5", Some("primary")), ("Class 6", Some("primary"))]
        );
    }

    #[test]
    fn entries_carry_their_own_stage_and_fall_back_to_the_shared_one() {
        let got = items(&json!({"classes": [{"name": "A", "stage": "middle"}, {"name": "B"}, {"name": "b"}, {"name": "C", "stage": null}], "stage": "primary"})).unwrap();
        assert_eq!(
            got.iter()
                .map(|i| (i.name.as_str(), i.stage.map(Stage::as_str)))
                .collect::<Vec<_>>(),
            [
                ("A", Some("middle")),
                ("B", Some("primary")),
                ("C", Some("primary"))
            ]
        );
    }

    #[test]
    fn every_bad_shape_gets_the_legacy_sentence() {
        assert_eq!(
            msg(items(&json!({"names": 5}))),
            "Enter at least one {group} name."
        );
        assert_eq!(
            msg(items(&json!({"sections": {}}))),
            "Enter the {section} names."
        );
        assert_eq!(
            msg(items(&json!({"names": "A", "stage": "college"}))),
            STAGE
        );
        assert_eq!(msg(items(&json!({"names": "A", "stage": 5}))), STAGE);
        assert_eq!(
            msg(items(&json!({"classes": [{"name": "x".repeat(41)}]}))),
            "Use at most 40 characters."
        );
        assert_eq!(
            msg(items(&json!({"classes": [{"stage": "primary"}]}))),
            GROUP_NAME
        );
        assert_eq!(
            msg(items(&json!({"classes": [{"name": "A", "stage": "x"}]}))),
            STAGE
        );
        assert_eq!(
            msg(items(&json!({"classes": [1]}))),
            "each value in nested property classes must be either object or array"
        );
        assert_eq!(items(&json!({})).unwrap(), Vec::new());
    }

    #[test]
    fn sections_are_names_within_the_limits() {
        assert_eq!(
            sections(&json!({"sections": "A, B ;a"})).unwrap(),
            ["A", "B"]
        );
        assert_eq!(sections(&json!({})).unwrap(), Vec::<String>::new());
        assert_eq!(
            msg(sections(&json!({"sections": ["x".repeat(21)]}))),
            "{Section} names can have at most 20 characters."
        );
        let many: Vec<String> = (0..27).map(|i| format!("S{i}")).collect();
        assert_eq!(
            msg(sections(&json!({"sections": many}))),
            "{A group} can have at most 26 {section.many}."
        );
    }

    #[test]
    fn section_changes_check_capacity_the_way_the_dto_then_the_service_did() {
        let want = "Enter a whole number of places from 1 to 5000, or leave it empty.";
        assert_eq!(
            msg(section_changes(&json!({"capacity": "1e2"}))),
            want,
            "the DTO refuses it before the service reads it"
        );
        assert_eq!(msg(section_changes(&json!({"capacity": 0}))), want);
        assert_eq!(msg(section_changes(&json!({"capacity": true}))), want);
        assert_eq!(
            section_changes(&json!({"capacity": "40"}))
                .unwrap()
                .capacity,
            Change::Set(Some(40))
        );
        assert_eq!(
            section_changes(&json!({"capacity": ""})).unwrap().capacity,
            Change::Set(None)
        );
        assert_eq!(
            section_changes(&json!({"classTeacherId": ""}))
                .unwrap()
                .teacher,
            Change::Set(None)
        );
        assert_eq!(msg(section_changes(&json!({"classTeacherId": 5}))), MEMBER);
        assert_eq!(msg(section_changes(&json!({"name": 5}))), SECTION_NAME);
    }
}
