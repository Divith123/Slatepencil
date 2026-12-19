//! The student import's row reader.

use serde::Serialize;
use serde_json::Value;

use crate::bulk::{
    readers::rows::loose_words,
    shared::cells::{RowProblem, parse_relation, person_cells, read_source},
};

/// The most students in one file.
pub const STUDENTS_MAX_ROWS: usize = 2000;

/// The adult a student row names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StudentGuardian {
    /// Their name.
    pub name: String,
    /// Their relation.
    pub relation: &'static str,
    /// Digits, or empty.
    pub phone: String,
    /// Lower case, or empty.
    pub email: String,
}

/// One student of the file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedStudentRow {
    /// The row's line.
    pub line: i64,
    /// Given names.
    pub first_name: String,
    /// Family name.
    pub last_name: String,
    /// The admission number, when the row has one.
    pub admission_number: Option<String>,
    /// `male`, `female`, `other` or blank.
    pub gender: Option<&'static str>,
    /// `YYYY-MM-DD` or blank.
    pub date_of_birth: Option<String>,
    /// `YYYY-MM-DD` or blank.
    pub admission_date: Option<String>,
    /// Where they live.
    pub address: String,
    /// The class, as typed.
    pub class_name: String,
    /// The section, as typed.
    pub section_name: String,
    /// `active` or `former`.
    pub status: &'static str,
    /// The adult the row names, if any.
    pub guardian: Option<StudentGuardian>,
}

/// A status as a person writes it; blank is a current student, a word not listed is `None`.
fn read_status(text: &str) -> Option<&'static str> {
    match loose_words(text).as_str() {
        "" | "active" | "current" | "studying" | "enrolled" => Some("active"),
        "former" | "left" | "alumni" | "graduated" | "passed out" | "transferred" | "withdrawn" => {
            Some("former")
        }
        _ => None,
    }
}

/// Turns one spreadsheet row, already mapped to our field names, into a student to add, or says
/// what is wrong with it. Blank cells are fine; a cell that is filled in but not understood is not.
/// `year` is the current year.
///
/// # Errors
///
/// The row's line and the sentence that says what is wrong.
///
/// ```
/// use domain_operations::bulk::student_row;
/// use serde_json::json;
///
/// let row = student_row(&json!({"fullName": "Asha Rao", "status": "Left"}), 0, 2026).unwrap();
/// assert_eq!((row.first_name.as_str(), row.status), ("Asha", "former"));
/// ```
pub fn student_row(raw: &Value, index: usize, year: i64) -> Result<ParsedStudentRow, RowProblem> {
    let (cells, line) = read_source(raw, index);
    let fail = |message: String| RowProblem { line, message };
    let person = person_cells(&cells, year).map_err(fail)?;
    let admission_date = cells
        .date("admissionDate", "Admission date", year)
        .map_err(fail)?;

    let guardian_name = cells.field("guardianName", 120);
    let Some(guardian_phone) = cells.phone("guardianPhone") else {
        return Err(fail(
            "The {guardian}'s phone number is not valid.".to_owned(),
        ));
    };
    let Some(guardian_email) = cells.email("guardianEmail") else {
        return Err(fail("The {guardian}'s email is not valid.".to_owned()));
    };
    if guardian_name.is_empty() && (!guardian_phone.is_empty() || !guardian_email.is_empty()) {
        return Err(fail(
            "{A guardian}'s phone or email needs the {guardian}'s name.".to_owned(),
        ));
    }
    let Some(status) = read_status(&cells.field("status", 30)) else {
        return Err(fail(format!(
            "Status \"{}\" is not current or former.",
            cells.field("status", 30)
        )));
    };
    let class_name = cells.field("className", 40);
    if status == "former" && !class_name.is_empty() {
        return Err(fail(
            "A former {person} is not in {a group}; leave the {group} blank.".to_owned(),
        ));
    }
    let admission_number = Some(cells.field("admissionNumber", 40)).filter(|n| !n.is_empty());
    Ok(ParsedStudentRow {
        line,
        first_name: person.first_name,
        last_name: person.last_name,
        admission_number,
        gender: person.gender,
        date_of_birth: person.date_of_birth,
        admission_date,
        address: cells.field("address", 500),
        class_name,
        section_name: cells.field("sectionName", 20),
        status,
        guardian: (!guardian_name.is_empty()).then(|| StudentGuardian {
            name: guardian_name,
            relation: parse_relation(&cells.field("guardianRelation", 30)),
            phone: guardian_phone,
            email: guardian_email,
        }),
    })
}
