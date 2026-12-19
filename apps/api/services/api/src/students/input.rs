//! Reading the bodies of the student endpoints, with the legacy's sentences.

use api_contract::ApiError;
use domain_core::{
    loose::{Reading, parse_date, parse_email, parse_phone},
    text::{clean_text, is_js_space},
};
use serde_json::Value;

use crate::http::Field;

/// What a request said about the fields of a student; a field not mentioned is left alone.
///
/// The outer `Option` is "mentioned", the inner one "cleared": a PATCH tells absent, `null` and a
/// value apart.
#[allow(clippy::option_option)]
#[derive(Debug, Default)]
pub(super) struct StudentInput {
    pub(super) first_name: Option<String>,
    pub(super) last_name: Option<String>,
    pub(super) admission_number: Option<Option<String>>,
    pub(super) gender: Option<Option<&'static str>>,
    pub(super) date_of_birth: Option<Option<String>>,
    pub(super) admission_date: Option<Option<String>>,
    pub(super) address: Option<String>,
    /// `Some(None)` clears the class.
    pub(super) class_id: Option<Option<String>>,
    pub(super) section_id: Option<Option<String>>,
}

fn length_message(name: &str, max: usize) -> String {
    format!("{name} must be shorter than or equal to {max} characters")
}

fn field<'a>(body: &'a Value, name: &str) -> Field<'a> {
    match body.get(name) {
        None => Field::Missing,
        Some(Value::Null) => Field::Null,
        Some(v) => Field::Set(v),
    }
}

/// Text of at most `max` characters after trimming (`@Trim() @MaxLength(n)`); anything that is not
/// text is told the length sentence, as the legacy told it.
fn trimmed(
    value: &Value,
    name: &str,
    max: usize,
    message: Option<&str>,
) -> Result<String, ApiError> {
    match value {
        Value::String(s) => {
            let t = s.trim_matches(is_js_space);
            if t.chars().count() > max {
                return Err(ApiError::invalid(
                    message.map_or_else(|| length_message(name, max), str::to_owned),
                ));
            }
            Ok(t.to_owned())
        }
        _ => Err(ApiError::invalid(
            message.map_or_else(|| length_message(name, max), str::to_owned),
        )),
    }
}

fn untrimmed(value: &Value, name: &str, max: usize) -> Result<String, ApiError> {
    match value {
        Value::String(s) if s.chars().count() <= max => Ok(s.clone()),
        _ => Err(ApiError::invalid(length_message(name, max))),
    }
}

const NAME: &str = "Enter the {person}'s name.";

/// A gender as people write it.
#[allow(clippy::option_option)] // `None` is unreadable, `Some(None)` blank
fn gender_of(text: &str) -> Option<Option<&'static str>> {
    let t = text.trim_matches(is_js_space).to_lowercase();
    match t.as_str() {
        "" => Some(None),
        "male" | "m" | "boy" | "man" => Some(Some("male")),
        "female" | "f" | "girl" | "woman" => Some(Some("female")),
        "other" | "o" | "transgender" | "non-binary" | "nonbinary" => Some(Some("other")),
        _ => None,
    }
}

fn date_of(text: &str, year: i64) -> Result<Option<String>, ApiError> {
    match parse_date(text, year) {
        Reading::Blank => Ok(None),
        Reading::Value(d) => Ok(Some(d)),
        Reading::Unreadable => Err(ApiError::invalid("Enter a valid date.")),
    }
}

/// Reads a student body. With `creating`, the first name is required.
///
/// # Errors
///
/// The sentence for the first field that is wrong.
pub(super) fn student(body: &Value, creating: bool, year: i64) -> Result<StudentInput, ApiError> {
    let mut out = StudentInput::default();
    match field(body, "firstName") {
        Field::Set(v) => {
            let t = match v {
                Value::String(s) => s.trim_matches(is_js_space),
                _ => return Err(ApiError::invalid(NAME)),
            };
            if t.chars().count() > 80 {
                return Err(ApiError::invalid("Keep it under 80 characters."));
            }
            if t.is_empty() {
                return Err(ApiError::invalid(NAME));
            }
            out.first_name = Some(clean_text(t, 80));
        }
        Field::Missing | Field::Null if creating => return Err(ApiError::invalid(NAME)),
        Field::Missing | Field::Null => {}
    }
    if let Field::Set(v) = field(body, "lastName") {
        out.last_name = Some(clean_text(&trimmed(v, "lastName", 80, None)?, 80));
    }
    match field(body, "admissionNumber") {
        Field::Set(v) => {
            let t = clean_text(&trimmed(v, "admissionNumber", 40, None)?, 40);
            out.admission_number = Some((!t.is_empty()).then_some(t));
        }
        Field::Null => out.admission_number = Some(None),
        Field::Missing => {}
    }
    match field(body, "gender") {
        Field::Set(v) => {
            let text = untrimmed(v, "gender", 20)?;
            out.gender = Some(
                gender_of(&text)
                    .ok_or_else(|| ApiError::invalid("Gender must be male, female or other."))?,
            );
        }
        Field::Null => out.gender = Some(None),
        Field::Missing => {}
    }
    for (name, slot) in [
        ("dateOfBirth", &mut out.date_of_birth),
        ("admissionDate", &mut out.admission_date),
    ] {
        match field(body, name) {
            Field::Set(v) => *slot = Some(date_of(&untrimmed(v, name, 40)?, year)?),
            Field::Null => *slot = Some(None),
            Field::Missing => {}
        }
    }
    if let Field::Set(v) = field(body, "address") {
        out.address = Some(clean_text(&trimmed(v, "address", 500, None)?, 500));
    }
    for (name, slot) in [
        ("classId", &mut out.class_id),
        ("sectionId", &mut out.section_id),
    ] {
        match field(body, name) {
            // An empty string means "not given": the form left it blank.
            Field::Set(Value::String(s)) if s.is_empty() => {}
            Field::Set(v) => *slot = Some(Some(untrimmed(v, name, 64)?)),
            Field::Null => *slot = Some(None),
            Field::Missing => {}
        }
    }
    Ok(out)
}

/// What a guardian body said.
#[derive(Debug, Default)]
pub(super) struct GuardianInput {
    pub(super) name: Option<String>,
    pub(super) relation: Option<&'static str>,
    pub(super) phone: Option<String>,
    pub(super) email: Option<String>,
    pub(super) primary: bool,
}

const GUARDIAN_NAME: &str = "Enter the {guardian}'s name.";

fn relation_of(text: &str) -> &'static str {
    let t = text.trim_matches(is_js_space).to_lowercase();
    match t.as_str() {
        "father" | "dad" | "papa" => "father",
        "mother" | "mom" | "mum" | "mummy" => "mother",
        "guardian" | "parent" | "" => "guardian",
        _ => "other",
    }
}

/// Reads a guardian body. A new guardian must have a name.
///
/// # Errors
///
/// The sentence for the first field that is wrong.
pub(super) fn guardian(body: &Value, creating: bool) -> Result<GuardianInput, ApiError> {
    let mut out = GuardianInput::default();
    match field(body, "name") {
        Field::Set(v) => {
            let name = clean_text(&trimmed(v, "name", 120, None)?, 120);
            if name.is_empty() {
                return Err(ApiError::invalid(GUARDIAN_NAME));
            }
            out.name = Some(name);
        }
        Field::Missing | Field::Null if creating => return Err(ApiError::invalid(GUARDIAN_NAME)),
        Field::Missing | Field::Null => {}
    }
    if let Field::Set(v) = field(body, "relation") {
        out.relation = Some(relation_of(&untrimmed(v, "relation", 20)?));
    }
    if let Field::Set(v) = field(body, "phone") {
        out.phone = Some(match parse_phone(&untrimmed(v, "phone", 40)?) {
            Reading::Blank => String::new(),
            Reading::Value(p) => p,
            Reading::Unreadable => return Err(ApiError::invalid("Enter a valid phone number.")),
        });
    }
    if let Field::Set(v) = field(body, "email") {
        out.email = Some(match parse_email(&untrimmed(v, "email", 160)?) {
            Reading::Blank => String::new(),
            Reading::Value(e) => e,
            Reading::Unreadable => return Err(ApiError::invalid("Enter a valid email address.")),
        });
    }
    match body.get("isPrimary") {
        None | Some(Value::Null) => {}
        Some(Value::Bool(b)) => out.primary = *b,
        Some(_) => return Err(ApiError::invalid("isPrimary must be a boolean value")),
    }
    Ok(out)
}

/// The ids a bulk delete names: at least one text.
///
/// # Errors
///
/// `Choose at least one student.`
pub(super) fn student_ids(body: &Value) -> Result<Vec<String>, ApiError> {
    let ids: Vec<String> = body
        .get("ids")
        .and_then(Value::as_array)
        .map_or_default(|list| {
            list.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        });
    if ids.is_empty() {
        return Err(ApiError::invalid("Choose at least one student."));
    }
    Ok(ids)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn said(r: Result<impl std::fmt::Debug, ApiError>) -> String {
        r.unwrap_err().to_string()
    }

    #[test]
    fn a_new_student_needs_a_name_and_every_field_is_judged_in_the_legacy_words() {
        assert_eq!(said(student(&json!({}), true, 2026)), NAME);
        assert_eq!(
            said(student(&json!({"firstName": "   "}), true, 2026)),
            NAME
        );
        assert_eq!(said(student(&json!({"firstName": 5}), true, 2026)), NAME);
        assert_eq!(
            said(student(&json!({"firstName": "x".repeat(81)}), true, 2026)),
            "Keep it under 80 characters."
        );
        assert_eq!(
            said(student(
                &json!({"firstName": "A", "gender": "robot"}),
                true,
                2026
            )),
            "Gender must be male, female or other."
        );
        assert_eq!(
            said(student(
                &json!({"firstName": "A", "dateOfBirth": "31/02/2014"}),
                true,
                2026
            )),
            "Enter a valid date."
        );
        assert_eq!(
            said(student(
                &json!({"firstName": "A", "address": "x".repeat(501)}),
                true,
                2026
            )),
            "address must be shorter than or equal to 500 characters"
        );
        assert_eq!(
            said(student(
                &json!({"firstName": "A", "classId": 5}),
                true,
                2026
            )),
            "classId must be shorter than or equal to 64 characters"
        );
    }

    #[test]
    fn what_is_left_out_is_left_alone_and_null_clears() {
        let none = student(&json!({}), false, 2026).unwrap();
        assert!(none.first_name.is_none() && none.class_id.is_none() && none.gender.is_none());
        let ok = student(
            &json!({"firstName": "  Asha   Rao ", "gender": "F", "dateOfBirth": "05/03/2014", "classId": null, "sectionId": "", "admissionNumber": " "}),
            false,
            2026,
        )
        .unwrap();
        assert_eq!(ok.first_name.as_deref(), Some("Asha Rao"));
        assert_eq!(ok.gender, Some(Some("female")));
        assert_eq!(ok.date_of_birth, Some(Some("2014-03-05".to_owned())));
        assert_eq!(ok.class_id, Some(None), "null clears the class");
        assert_eq!(ok.section_id, None, "an empty box is not an answer");
        assert_eq!(ok.admission_number, Some(None));
    }

    #[test]
    fn guardians() {
        assert_eq!(said(guardian(&json!({}), true)), GUARDIAN_NAME);
        assert_eq!(
            said(guardian(&json!({"name": "A", "phone": "123"}), true)),
            "Enter a valid phone number."
        );
        assert_eq!(
            said(guardian(&json!({"name": "A", "email": "nope"}), true)),
            "Enter a valid email address."
        );
        assert_eq!(
            said(guardian(&json!({"name": "A", "isPrimary": "yes"}), true)),
            "isPrimary must be a boolean value"
        );
        let ok = guardian(&json!({"name": " Rao  K ", "relation": "Dad", "phone": "+91 98765 43210", "email": " A@B.CO ", "isPrimary": true}), true).unwrap();
        assert_eq!(
            (
                ok.name.as_deref(),
                ok.relation,
                ok.phone.as_deref(),
                ok.email.as_deref(),
                ok.primary
            ),
            (
                Some("Rao K"),
                Some("father"),
                Some("+919876543210"),
                Some("a@b.co"),
                true
            )
        );
        assert_eq!(
            guardian(&json!({"relation": "uncle"}), false)
                .unwrap()
                .relation,
            Some("other")
        );
        assert_eq!(said(guardian(&json!({"name": ""}), false)), GUARDIAN_NAME);
    }

    #[test]
    fn ids() {
        assert_eq!(
            said(student_ids(&json!({}))),
            "Choose at least one student."
        );
        assert_eq!(
            student_ids(&json!({"ids": ["a", 5, "b"]})).unwrap(),
            ["a", "b"]
        );
    }
}
