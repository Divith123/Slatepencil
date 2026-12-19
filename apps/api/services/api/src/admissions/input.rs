//! The admissions bodies and query strings, judged as `admissions.dto.ts` and `leads.dto.ts`
//! declared them, and the values read from them as `AdmissionsService.readValues` read them.
//! `tests/parity/people/admissions_dto.rs` holds the DTO part to the legacy pipe on seeded input.

use api_contract::ApiError;
use serde_json::{Map, Value};

use crate::http::{
    Check, Checked, Declared, PAGE_RULES, Params, Rule, SEARCH_RULE, Test, check, query_object,
};

/// How a family was last reached.
pub(super) const CHANNELS: [&str; 5] = ["phone", "email", "whatsapp", "visit", "other"];
/// The states of a paper.
pub(super) const PAPER_STATUSES: [&str; 3] = ["required", "received", "verified"];

const fn declared(optional: bool, trim: bool, checks: &'static [Check]) -> Declared<'static> {
    Declared {
        optional,
        trim,
        number: false,
        checks,
    }
}

const NAME_SAID: &str = "Enter the applicant's name.";
const FIRST_NAME: Declared<'static> = declared(
    false,
    true,
    &[
        Check::said(Test::IsString, NAME_SAID),
        Check::said(Test::NotEmpty, NAME_SAID),
        Check::new(Test::MaxLength(80)),
    ],
);
const FIRST_NAME_CHANGE: Declared<'static> = declared(
    true,
    true,
    &[
        Check::said(Test::IsString, NAME_SAID),
        Check::said(Test::NotEmpty, NAME_SAID),
        Check::new(Test::MaxLength(80)),
    ],
);
const LAST_NAME: Declared<'static> = declared(
    true,
    true,
    &[Check::new(Test::IsString), Check::new(Test::MaxLength(80))],
);
const GUARDIAN_NAME: Declared<'static> = declared(
    true,
    true,
    &[Check::new(Test::IsString), Check::new(Test::MaxLength(120))],
);
const ADDRESS: Declared<'static> = declared(
    true,
    true,
    &[Check::new(Test::IsString), Check::new(Test::MaxLength(500))],
);
const CAMPAIGN: Declared<'static> = declared(
    true,
    true,
    &[Check::new(Test::IsString), Check::new(Test::MaxLength(80))],
);
const OWNER: Declared<'static> = declared(
    true,
    false,
    &[Check::said(Test::Uuid, "That is not a valid person.")],
);

const BODY_TAIL: [(&str, Rule); 11] = [
    ("lastName", Rule::Declared(&LAST_NAME)),
    ("guardianName", Rule::Declared(&GUARDIAN_NAME)),
    ("address", Rule::Declared(&ADDRESS)),
    ("gender", Rule::Text(20)),
    ("dateOfBirth", Rule::Text(40)),
    ("phone", Rule::Text(40)),
    ("email", Rule::Text(160)),
    ("guardianRelation", Rule::Text(20)),
    ("source", Rule::Text(20)),
    ("campaign", Rule::Declared(&CAMPAIGN)),
    ("ownerId", Rule::Declared(&OWNER)),
];
const CLASS_ID: (&str, Rule) = ("classId", Rule::Text(64));

fn applicant_rules(first: &'static Declared<'static>) -> Vec<(&'static str, Rule)> {
    let mut rules = vec![("firstName", Rule::Declared(first))];
    rules.extend(BODY_TAIL);
    rules.push(CLASS_ID);
    rules
}

/// An empty string in these fields means "not given" (`@BlankIsAbsent()`). Forms and requests read
/// their bodies and queries the same way.
#[must_use]
pub fn blank_is_absent(body: &Value, names: &[&str]) -> Value {
    match body {
        Value::Object(map) => Value::Object(
            map.iter()
                .filter(|(key, value)| {
                    !(names.contains(&key.as_str()) && value.as_str() == Some(""))
                })
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect::<Map<_, _>>(),
        ),
        other => other.clone(),
    }
}

/// A new enquiry (`ApplicantBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn applicant_body(body: &Value) -> Result<Checked, ApiError> {
    check(
        &blank_is_absent(body, &["ownerId", "classId"]),
        &applicant_rules(&FIRST_NAME),
    )
}

/// Changes to an applicant (`ApplicantChanges`): every field optional.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn applicant_changes(body: &Value) -> Result<Checked, ApiError> {
    check(
        &blank_is_absent(body, &["ownerId", "classId"]),
        &applicant_rules(&FIRST_NAME_CHANGE),
    )
}

const TO: Declared<'static> = declared(
    false,
    false,
    &[
        Check::said(Test::IsString, "Choose the stage to move to."),
        Check::new(Test::MaxLength(20)),
    ],
);
const REASON: Declared<'static> = declared(
    true,
    true,
    &[Check::new(Test::IsString), Check::new(Test::MaxLength(300))],
);

/// Moving an applicant to another stage (`MoveBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn move_body(body: &Value) -> Result<Checked, ApiError> {
    check(
        &blank_is_absent(body, &["sectionId"]),
        &[
            ("to", Rule::Declared(&TO)),
            ("reason", Rule::Declared(&REASON)),
            ("sectionId", Rule::Text(64)),
        ],
    )
}

const ADMISSION_NUMBER: Declared<'static> = declared(
    true,
    true,
    &[Check::new(Test::IsString), Check::new(Test::MaxLength(40))],
);

/// Enrolling an applicant (`EnrollBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn enroll_body(body: &Value) -> Result<Checked, ApiError> {
    check(
        body,
        &[("admissionNumber", Rule::Declared(&ADMISSION_NUMBER))],
    )
}

const PAPER_SAID: &str = "Name the document.";
const PAPER_NAME: Declared<'static> = declared(
    false,
    true,
    &[
        Check::said(Test::IsString, PAPER_SAID),
        Check::said(Test::NotEmpty, PAPER_SAID),
        Check::new(Test::MaxLength(80)),
    ],
);

/// A paper to add (`PaperBody`).
///
/// # Errors
///
/// "Name the document." for a name that is not text or is empty.
pub fn paper_body(body: &Value) -> Result<Checked, ApiError> {
    check(body, &[("name", Rule::Declared(&PAPER_NAME))])
}

const STATE_SAID: &str = "Choose the state of the document.";
const PAPER_STATUS: Declared<'static> = declared(
    false,
    false,
    &[
        Check::said(Test::IsString, STATE_SAID),
        Check::said(Test::IsIn(&PAPER_STATUSES), STATE_SAID),
    ],
);

/// The state of a paper (`PaperStatusBody`).
///
/// # Errors
///
/// "Choose the state of the document."
pub fn paper_status_body(body: &Value) -> Result<Checked, ApiError> {
    check(body, &[("status", Rule::Declared(&PAPER_STATUS))])
}

const REACHED_SAID: &str = "Choose how the family was reached.";
const CHANNEL: Declared<'static> = declared(
    false,
    false,
    &[
        Check::said(Test::IsString, REACHED_SAID),
        Check::said(Test::IsIn(&CHANNELS), REACHED_SAID),
    ],
);
const NOTE: Declared<'static> = declared(
    true,
    true,
    &[Check::new(Test::IsString), Check::new(Test::MaxLength(300))],
);

/// One contact with a family (`ContactBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn contact_body(body: &Value) -> Result<Checked, ApiError> {
    check(
        body,
        &[
            ("channel", Rule::Declared(&CHANNEL)),
            ("note", Rule::Declared(&NOTE)),
        ],
    )
}

/// The applicants list's query string (`ApplicantsQueryDto`).
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn applicants_query(query: &Value) -> Result<Checked, ApiError> {
    check(
        query,
        &[
            ("stage", Rule::Text(20)),
            ("classId", Rule::Text(64)),
            ("sort", Rule::Text(40)),
            PAGE_RULES[0],
            PAGE_RULES[1],
            SEARCH_RULE,
        ],
    )
}

const BOARD_Q: Declared<'static> = declared(
    true,
    true,
    &[Check::new(Test::IsString), Check::new(Test::MaxLength(80))],
);

/// The board's query string (`BoardQueryDto`).
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn board_query(query: &Value) -> Result<Checked, ApiError> {
    check(
        query,
        &[("q", Rule::Declared(&BOARD_Q)), ("classId", Rule::Text(64))],
    )
}

const OVERDUE: Declared<'static> =
    declared(true, false, &[Check::new(Test::IsIn(&["true", "false"]))]);

/// The leads inbox's query string (`LeadsQueryDto`).
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn leads_query(query: &Value) -> Result<Checked, ApiError> {
    check(
        query,
        &[
            ("stage", Rule::Text(20)),
            ("classId", Rule::Text(64)),
            ("owner", Rule::Text(64)),
            ("source", Rule::Text(40)),
            ("overdue", Rule::Declared(&OVERDUE)),
            ("sort", Rule::Text(40)),
            PAGE_RULES[0],
            PAGE_RULES[1],
            SEARCH_RULE,
        ],
    )
}

const MATCH_PHONE: Declared<'static> = declared(
    true,
    true,
    &[Check::new(Test::IsString), Check::new(Test::MaxLength(40))],
);
const MATCH_EMAIL: Declared<'static> = declared(
    true,
    true,
    &[Check::new(Test::IsString), Check::new(Test::MaxLength(160))],
);

/// The duplicate search's query string (`MatchesQueryDto`).
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn matches_query(query: &Value) -> Result<Checked, ApiError> {
    check(
        query,
        &[
            ("phone", Rule::Declared(&MATCH_PHONE)),
            ("email", Rule::Declared(&MATCH_EMAIL)),
        ],
    )
}

/// A query string judged by `judge`.
pub(super) fn query(
    params: &Params,
    judge: fn(&Value) -> Result<Checked, ApiError>,
) -> Result<Checked, ApiError> {
    judge(&query_object(params))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn said(result: Result<impl std::fmt::Debug, ApiError>) -> String {
        result.unwrap_err().to_string()
    }

    #[test]
    fn a_new_enquiry_needs_a_name_and_every_field_is_judged_in_the_legacy_words() {
        // The last decorator written is judged first, so a name that is missing or not text is told
        // the length sentence, and only text that is empty once trimmed is told to enter a name.
        let long = "firstName must be shorter than or equal to 80 characters";
        assert_eq!(said(applicant_body(&json!({}))), long);
        assert_eq!(said(applicant_body(&json!({"firstName": 5}))), long);
        assert_eq!(said(applicant_body(&json!({"firstName": "  "}))), NAME_SAID);
        assert_eq!(
            said(applicant_body(&json!({"firstName": "x".repeat(81)}))),
            "firstName must be shorter than or equal to 80 characters"
        );
        assert_eq!(
            said(applicant_body(
                &json!({"firstName": "A", "ownerId": "nope"})
            )),
            "That is not a valid person."
        );
        assert!(applicant_body(&json!({"firstName": "A", "ownerId": ""})).is_ok());
        assert_eq!(
            said(applicant_changes(&json!({"classId": 5}))),
            "classId must be shorter than or equal to 64 characters"
        );
        assert!(applicant_changes(&json!({"firstName": null})).is_ok());
    }
}
