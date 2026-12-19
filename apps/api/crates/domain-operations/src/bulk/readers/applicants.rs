//! Enquiries from before the institution used Slatepencil.

use std::collections::HashSet;

use domain_core::names::full_name;
use serde::Serialize;
use serde_json::Value;

use crate::bulk::{
    shared::cells::{RowProblem, parse_relation, person_cells, read_source},
    shared::plan::{ClassFind, Planned, class_named},
};

/// The most enquiries in one file.
pub const APPLICANTS_MAX_ROWS: usize = 2000;

fn fail<T>(line: i64, message: impl Into<String>) -> Result<T, RowProblem> {
    Err(RowProblem {
        line,
        message: message.into(),
    })
}

/// What a file may start an enquiry in, as a person writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageWord {
    /// `enquiry`, `applied`, `declined` or `withdrawn`.
    Stage(&'static str),
    /// A stage only Slatepencil can set (an offer, an enrolment).
    Beyond,
    /// Not a stage.
    Unknown,
}

/// The stage a cell names; blank is an enquiry (`readApplicantStage`).
///
/// ```
/// use domain_operations::bulk::{StageWord, read_applicant_stage};
///
/// assert_eq!(read_applicant_stage(" Lead "), StageWord::Stage("enquiry"));
/// assert_eq!(read_applicant_stage("enrolled"), StageWord::Beyond);
/// assert_eq!(read_applicant_stage("constructor"), StageWord::Unknown);
/// ```
#[must_use]
pub fn read_applicant_stage(text: &str) -> StageWord {
    let word = crate::js::trim(text).to_lowercase();
    StageWord::Stage(match word.as_str() {
        "" | "enquiry" | "enquired" | "inquiry" | "new" | "lead" => "enquiry",
        "applied" | "application" | "applying" => "applied",
        "declined" | "rejected" | "lost" => "declined",
        "withdrawn" | "withdrew" => "withdrawn",
        "offered" | "offer" | "accepted" | "enrolled" | "admitted" | "joined" => {
            return StageWord::Beyond;
        }
        _ => return StageWord::Unknown,
    })
}

/// How the family came, as it is written; blank is a walk-in and anything unknown is `other`.
///
/// ```
/// use domain_operations::bulk::read_applicant_source;
///
/// assert_eq!(read_applicant_source("Walk in"), "walk-in");
/// assert_eq!(read_applicant_source("a friend of a friend"), "other");
/// ```
#[must_use]
pub fn read_applicant_source(text: &str) -> &'static str {
    match crate::js::trim(text).to_lowercase().as_str() {
        "" | "walk-in" | "walk in" | "walkin" | "visit" => "walk-in",
        "phone" | "call" | "telephone" => "phone",
        "website" | "web" | "online" => "website",
        "referral" | "referred" | "reference" | "friend" => "referral",
        "campaign" | "ad" | "advert" | "social" | "event" => "campaign",
        _ => "other",
    }
}

/// One enquiry of the file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedApplicantRow {
    /// The row's line.
    pub line: i64,
    /// Given names.
    pub first_name: String,
    /// Family name.
    pub last_name: String,
    /// `male`, `female`, `other` or blank.
    pub gender: Option<&'static str>,
    /// `YYYY-MM-DD` or blank.
    pub date_of_birth: Option<String>,
    /// The adult who asked.
    pub guardian_name: String,
    /// Their relation.
    pub guardian_relation: &'static str,
    /// Digits, or empty.
    pub phone: String,
    /// Lower case, or empty.
    pub email: String,
    /// Where they live.
    pub address: String,
    /// The class they ask for, as typed.
    pub class_name: String,
    /// `enquiry`, `applied`, `declined` or `withdrawn`.
    pub stage: &'static str,
    /// How the family came.
    pub source: &'static str,
    /// When they first asked, or blank.
    pub enquired_on: Option<String>,
    /// Why a place was declined or the child withdrew; empty otherwise.
    pub reason: String,
}

/// Turns one row into an enquiry to add, or says what is wrong with it. `year` is the current year.
///
/// # Errors
///
/// The row's line and the sentence that says what is wrong.
///
/// ```
/// use domain_operations::bulk::applicant_row;
/// use serde_json::json;
///
/// let row = applicant_row(&json!({"firstName": "Asha", "phone": "9876543210"}), 0, 2026).unwrap();
/// assert_eq!((row.stage, row.source), ("enquiry", "walk-in"));
/// ```
pub fn applicant_row(
    raw: &Value,
    index: usize,
    year: i64,
) -> Result<ParsedApplicantRow, RowProblem> {
    let (cells, line) = read_source(raw, index);
    let person = person_cells(&cells, year).map_err(|message| RowProblem { line, message })?;
    let Some(phone) = cells.phone("phone") else {
        return fail(line, "The phone number is not valid.");
    };
    let Some(email) = cells.email("email") else {
        return fail(line, "The email is not valid.");
    };
    let enquired_on = cells
        .date("enquiredOn", "Enquiry date", year)
        .map_err(|message| RowProblem { line, message })?;
    let stage = match read_applicant_stage(&cells.field("stage", 40)) {
        StageWord::Stage(stage) => stage,
        StageWord::Unknown => {
            return fail(
                line,
                format!(
                    "Stage \"{}\" is not enquiry, applied, declined or withdrawn.",
                    cells.field("stage", 40)
                ),
            );
        }
        StageWord::Beyond => {
            return fail(
                line,
                "Offers and enrolments are made in Slatepencil, so a place is held and {a person} is made. Load them as applied, then move them.",
            );
        }
    };
    let reason = cells.field("reason", 300);
    let closes = matches!(stage, "declined" | "withdrawn");
    if closes && reason.is_empty() {
        return fail(
            line,
            if stage == "declined" {
                "Say why the place was declined."
            } else {
                "Say why they withdrew."
            },
        );
    }
    let class_name = cells.field("className", 80);
    if stage == "applied" {
        if phone.is_empty() && email.is_empty() {
            return fail(
                line,
                "An application needs a phone number or an email, so the family can be reached.",
            );
        }
        if class_name.is_empty() {
            return fail(
                line,
                "An application needs the {group} they are applying for.",
            );
        }
    }
    Ok(ParsedApplicantRow {
        line,
        first_name: person.first_name,
        last_name: person.last_name,
        gender: person.gender,
        date_of_birth: person.date_of_birth,
        guardian_name: cells.field("guardianName", 120),
        guardian_relation: parse_relation(&cells.field("guardianRelation", 30)),
        phone,
        email,
        address: cells.field("address", 500),
        class_name,
        stage,
        source: read_applicant_source(&cells.field("source", 30)),
        enquired_on,
        reason: if closes { reason } else { String::new() },
    })
}

/// An enquiry to add.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplicantToAdd {
    /// The row it came from.
    #[serde(flatten)]
    pub row: ParsedApplicantRow,
    /// The class they ask for, when the row names one.
    pub class_id: Option<String>,
}

/// An enquiry the institution already has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredApplicant {
    /// Given names.
    pub first_name: String,
    /// Family name.
    pub last_name: String,
    /// Their phone.
    pub phone: String,
    /// Their email.
    pub email: String,
    /// Date of birth, if recorded.
    pub date_of_birth: Option<String>,
}

/// How two enquiries are told apart: the name and whatever reaches the family or the child.
fn identity(
    first: &str,
    last: &str,
    phone: &str,
    email: &str,
    date_of_birth: Option<&str>,
) -> String {
    let name = crate::js::trim(&format!("{first} {last}")).to_lowercase();
    let digits: String = phone.chars().filter(char::is_ascii_digit).collect();
    let reach = if !digits.is_empty() {
        digits
    } else if !email.is_empty() {
        email.to_lowercase()
    } else {
        date_of_birth.unwrap_or_default().to_owned()
    };
    format!("{name}|{reach}")
}

/// Sets the file's enquiries against the institution's classes and the enquiries it already has.
/// The same child with the same phone, email or birth date is the same enquiry, so loading a file
/// twice adds nobody twice. A class the file names must be one the institution has.
#[must_use]
pub fn plan_applicants(
    rows: &[ParsedApplicantRow],
    find: &dyn Fn(&str) -> ClassFind,
    have: &[StoredApplicant],
) -> Planned<ApplicantToAdd> {
    let stored: HashSet<String> = have
        .iter()
        .map(|a| {
            identity(
                &a.first_name,
                &a.last_name,
                &a.phone,
                &a.email,
                a.date_of_birth.as_deref(),
            )
        })
        .collect();
    let mut seen = HashSet::new();
    let mut plan = Planned::default();
    for row in rows {
        let Some(class_id) = class_named(&row.class_name, find, row.line, &mut plan.problems, "")
        else {
            continue;
        };
        let id = identity(
            &row.first_name,
            &row.last_name,
            &row.phone,
            &row.email,
            row.date_of_birth.as_deref(),
        );
        if !seen.insert(id.clone()) {
            plan.problems.push(RowProblem {
                line: row.line,
                message: format!(
                    "{} is listed twice. Add a phone number or birth date to tell them apart.",
                    full_name(&row.first_name, Some(&row.last_name))
                ),
            });
            continue;
        }
        if stored.contains(&id) {
            plan.already_there += 1;
        } else {
            plan.to_add.push(ApplicantToAdd {
                row: row.clone(),
                class_id,
            });
        }
    }
    plan
}
