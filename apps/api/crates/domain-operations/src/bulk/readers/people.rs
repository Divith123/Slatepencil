//! Guardians for students the institution has.

use std::collections::HashMap;

use domain_core::text::escape_braces;
use serde::Serialize;
use serde_json::Value;

use crate::bulk::{
    shared::cells::{RowProblem, parse_relation, read_source},
    shared::plan::{Planned, student_numbered},
};

/// The most guardian rows in one file.
pub const GUARDIANS_MAX_ROWS: usize = 4000;
const GUARDIANS_PER_STUDENT_MAX: usize = 6;

fn fail<T>(line: i64, message: impl Into<String>) -> Result<T, RowProblem> {
    Err(RowProblem {
        line,
        message: message.into(),
    })
}

/// A row naming one more adult for a student.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedGuardianRow {
    /// The row's line.
    pub line: i64,
    /// The student's admission number.
    pub admission_number: String,
    /// The adult's name.
    pub name: String,
    /// `father`, `mother`, `guardian` or `other`.
    pub relation: &'static str,
    /// Digits, or empty.
    pub phone: String,
    /// Lower case, or empty.
    pub email: String,
}

/// Reads a row naming one more adult for a student: whose, and who they are.
///
/// # Errors
///
/// The row's line and the sentence that says what is wrong.
///
/// ```
/// use domain_operations::bulk::guardian_row;
/// use serde_json::json;
///
/// let row = guardian_row(&json!({"admissionNumber": "A1", "name": "Rita", "relation": "mum"}), 0).unwrap();
/// assert_eq!(row.relation, "mother");
/// ```
pub fn guardian_row(raw: &Value, index: usize) -> Result<ParsedGuardianRow, RowProblem> {
    let (cells, line) = read_source(raw, index);
    let admission_number = cells.field("admissionNumber", 60);
    if admission_number.is_empty() {
        return fail(line, "The {person}'s {idNumber} is missing.");
    }
    let name = cells.field("name", 120);
    if name.is_empty() {
        return fail(line, "The {guardian}'s name is missing.");
    }
    let Some(phone) = cells.phone("phone") else {
        return fail(line, "The phone number is not valid.");
    };
    let Some(email) = cells.email("email") else {
        return fail(line, "The email is not valid.");
    };
    Ok(ParsedGuardianRow {
        line,
        admission_number,
        name,
        relation: parse_relation(&cells.field("relation", 30)),
        phone,
        email,
    })
}

/// An adult to add to a student.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GuardianToAdd {
    /// The row's line.
    pub line: i64,
    /// The student.
    pub student_id: String,
    /// The adult's name.
    pub name: String,
    /// Their relation.
    pub relation: &'static str,
    /// Digits, or empty.
    pub phone: String,
    /// Lower case, or empty.
    pub email: String,
    /// The first adult a student gets is the one the institution calls first.
    pub is_primary: bool,
}

/// An adult a student already has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldAdult {
    /// The student.
    pub student_id: String,
    /// Their name.
    pub name: String,
    /// Their phone.
    pub phone: String,
}

fn same_adult(a: (&str, &str), b: (&str, &str)) -> bool {
    a.0.to_lowercase() == b.0.to_lowercase() && a.1 == b.1
}

/// Sets the file's adults against the students and the adults they already have. The same name with
/// the same phone is the same adult, so a file loaded twice adds nobody twice. The first adult a
/// student gets is the primary one. A student can have only so many adults.
#[must_use]
pub fn plan_guardians(
    rows: &[ParsedGuardianRow],
    students: &HashMap<String, String>,
    have: &[HeldAdult],
) -> Planned<GuardianToAdd> {
    let mut held: HashMap<String, Vec<(String, String)>> = HashMap::new();
    for item in have {
        held.entry(item.student_id.clone())
            .or_default()
            .push((item.name.clone(), item.phone.clone()));
    }
    let mut plan = Planned::default();
    for row in rows {
        let Some(student_id) = student_numbered(
            students,
            &row.admission_number,
            row.line,
            &mut plan.problems,
        ) else {
            continue;
        };
        let adults = held.entry(student_id.clone()).or_default();
        if adults
            .iter()
            .any(|(n, p)| same_adult((n, p), (&row.name, &row.phone)))
        {
            plan.already_there += 1;
            continue;
        }
        if adults.len() >= GUARDIANS_PER_STUDENT_MAX {
            plan.problems.push(RowProblem {
                line: row.line,
                message: format!(
                    "{} would have more than {GUARDIANS_PER_STUDENT_MAX} {{guardian.many}}.",
                    escape_braces(&row.admission_number)
                ),
            });
            continue;
        }
        let is_primary = adults.is_empty();
        adults.push((row.name.clone(), row.phone.clone()));
        plan.to_add.push(GuardianToAdd {
            line: row.line,
            student_id,
            name: row.name.clone(),
            relation: row.relation,
            phone: row.phone.clone(),
            email: row.email.clone(),
            is_primary,
        });
    }
    plan
}
