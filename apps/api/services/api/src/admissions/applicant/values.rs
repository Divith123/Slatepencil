//! Reading the fields an applicant body names, as `AdmissionsService.readValues` read them before it
//! looked anything up.

use api_contract::ApiError;
use domain_core::{
    loose::{Reading, parse_date, parse_email, parse_phone},
    text::{clean_text, is_js_space},
};

use crate::http::{Checked, Field};

/// The relations an applicant's contact person may have.
const RELATIONS: [&str; 4] = ["father", "mother", "guardian", "other"];

/// What an applicant body says about each field, read the way the service read it. A field not
/// mentioned is `None`; `Some(None)` is "cleared".
#[allow(clippy::option_option)]
#[derive(Debug, Default, PartialEq, Eq)]
pub(in crate::admissions) struct Values {
    pub(in crate::admissions) first_name: Option<String>,
    pub(in crate::admissions) last_name: Option<String>,
    pub(in crate::admissions) guardian_name: Option<String>,
    pub(in crate::admissions) address: Option<String>,
    pub(in crate::admissions) gender: Option<Option<&'static str>>,
    pub(in crate::admissions) date_of_birth: Option<Option<String>>,
    pub(in crate::admissions) phone: Option<String>,
    pub(in crate::admissions) email: Option<String>,
    pub(in crate::admissions) guardian_relation: Option<&'static str>,
    pub(in crate::admissions) source: Option<&'static str>,
    pub(in crate::admissions) campaign: Option<String>,
    /// The member id asked for; `Some(None)` clears the owner.
    pub(in crate::admissions) owner_id: Option<Option<String>>,
    /// The class id asked for; `Some(None)` clears the class.
    pub(in crate::admissions) class_id: Option<Option<String>>,
}

impl Values {
    /// Whether the body named nothing to change.
    pub(in crate::admissions) fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

fn clean(checked: &Checked, name: &str, max: usize) -> Option<String> {
    match checked.field(name) {
        Field::Missing => None,
        Field::Null => Some(String::new()),
        Field::Set(value) => Some(clean_text(value.as_str().unwrap_or_default(), max)),
    }
}

fn text_of<'a>(checked: &'a Checked, name: &str) -> Option<&'a str> {
    match checked.field(name) {
        Field::Missing => None,
        Field::Null => Some(""),
        Field::Set(value) => Some(value.as_str().unwrap_or_default()),
    }
}

fn gender_of(text: &str) -> Result<Option<&'static str>, ApiError> {
    match text.trim_matches(is_js_space).to_lowercase().as_str() {
        "" => Ok(None),
        "male" | "m" | "boy" | "man" => Ok(Some("male")),
        "female" | "f" | "girl" | "woman" => Ok(Some("female")),
        "other" | "o" | "transgender" | "non-binary" | "nonbinary" => Ok(Some("other")),
        _ => Err(ApiError::invalid("Gender must be male, female or other.")),
    }
}

/// Reads the fields an applicant body names, as the legacy `readValues` did before it looked
/// anything up. `year` bounds the dates.
///
/// # Errors
///
/// The sentence of the first field that is not understood.
pub(in crate::admissions) fn read(checked: &Checked, year: i64) -> Result<Values, ApiError> {
    let mut out = Values {
        first_name: clean(checked, "firstName", 80),
        last_name: clean(checked, "lastName", 80),
        guardian_name: clean(checked, "guardianName", 120),
        address: clean(checked, "address", 500),
        ..Values::default()
    };
    if let Some(text) = text_of(checked, "gender") {
        out.gender = Some(gender_of(text)?);
    }
    if let Some(text) = text_of(checked, "dateOfBirth") {
        out.date_of_birth = Some(match parse_date(text, year) {
            Reading::Blank => None,
            Reading::Value(day) => Some(day),
            Reading::Unreadable => return Err(ApiError::invalid("Enter a valid date.")),
        });
    }
    if let Some(text) = text_of(checked, "phone") {
        out.phone = Some(match parse_phone(text) {
            Reading::Blank => String::new(),
            Reading::Value(phone) => phone,
            Reading::Unreadable => return Err(ApiError::invalid("Enter a valid phone number.")),
        });
    }
    if let Some(text) = text_of(checked, "email") {
        out.email = Some(match parse_email(text) {
            Reading::Blank => String::new(),
            Reading::Value(email) => email,
            Reading::Unreadable => {
                return Err(ApiError::invalid("Enter a valid email address."));
            }
        });
    }
    if let Some(text) = text_of(checked, "guardianRelation") {
        out.guardian_relation = Some(RELATIONS.iter().find(|r| **r == text).copied().ok_or_else(
            || ApiError::invalid("The relation must be father, mother, guardian or other."),
        )?);
    }
    if let Some(text) = text_of(checked, "source") {
        out.source = Some(
            domain_institution::admissions::SOURCES
                .iter()
                .find(|s| **s == text)
                .copied()
                .ok_or_else(|| {
                    ApiError::invalid(format!(
                        "The source must be one of: {}.",
                        domain_institution::admissions::SOURCES.join(", ")
                    ))
                })?,
        );
    }
    out.campaign = clean(checked, "campaign", 80);
    out.owner_id = match checked.field("ownerId") {
        Field::Missing => None,
        Field::Null => Some(None),
        Field::Set(value) => Some(value.as_str().map(str::to_owned)),
    };
    out.class_id = match checked.field("classId") {
        Field::Missing => None,
        Field::Null => Some(None),
        Field::Set(value) => Some(value.as_str().map(str::to_owned)),
    };
    Ok(out)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::admissions::input::applicant_changes;

    fn said(result: Result<impl std::fmt::Debug, ApiError>) -> String {
        result.unwrap_err().to_string()
    }

    #[test]
    fn values_are_read_as_the_service_read_them() {
        let checked = applicant_changes(&json!({
            "firstName": "  Asha   Rao ", "gender": "F", "dateOfBirth": "05/03/2014",
            "phone": "+91 98765 43210", "email": " A@B.CO ", "guardianRelation": "mother",
            "source": "phone", "classId": null, "ownerId": null, "address": null
        }))
        .unwrap();
        let v = read(&checked, 2026).unwrap();
        assert_eq!(v.first_name.as_deref(), Some("Asha Rao"));
        assert_eq!(v.gender, Some(Some("female")));
        assert_eq!(v.date_of_birth, Some(Some("2014-03-05".to_owned())));
        assert_eq!(v.phone.as_deref(), Some("+919876543210"));
        assert_eq!(v.email.as_deref(), Some("a@b.co"));
        assert_eq!((v.class_id, v.owner_id), (Some(None), Some(None)));
        assert_eq!(v.address.as_deref(), Some(""));
        let none = read(&applicant_changes(&json!({})).unwrap(), 2026).unwrap();
        assert_eq!(none, Values::default());
        for (body, sentence) in [
            (
                json!({"gender": "robot"}),
                "Gender must be male, female or other.",
            ),
            (json!({"dateOfBirth": "31/02/2014"}), "Enter a valid date."),
            (json!({"phone": "12"}), "Enter a valid phone number."),
            (json!({"email": "nope"}), "Enter a valid email address."),
            (
                json!({"guardianRelation": "uncle"}),
                "The relation must be father, mother, guardian or other.",
            ),
            (
                json!({"source": "billboard"}),
                "The source must be one of: walk-in, phone, website, referral, campaign, other.",
            ),
        ] {
            assert_eq!(
                said(read(&applicant_changes(&body).unwrap(), 2026)),
                sentence
            );
        }
    }
}
