//! What every import shares: limiting the file, finding repeats, and the report a person reads.

use std::collections::{HashMap, HashSet};

use domain_core::text::escape_braces;
use serde::Serialize;
use serde_json::Value;

use crate::bulk::shared::cells::RowProblem;
use crate::js::trim;

/// How many problems a report lists. Every row is still checked; the rest are counted.
pub const ERRORS_LISTED: usize = 500;

/// When this exact file was imported before.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportedBefore {
    /// Records that import added.
    pub created: i64,
    /// Who sent it.
    pub by_name: String,
    /// The day, in the institution's own zone.
    pub on: String,
    /// The time of day there.
    pub time: String,
}

/// What a person is told about a file, before or after it is added.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    /// Whether this was only a check.
    pub dry_run: bool,
    /// Rows in the file.
    pub total: usize,
    /// Rows that are fine and would be (or were) added.
    pub valid: usize,
    /// Records the import adds.
    pub to_add: usize,
    /// Records it added.
    pub created: usize,
    /// Rows whose record the institution already has.
    pub already_there: usize,
    /// The first problems, in line order.
    pub errors: Vec<RowProblem>,
    /// Problems beyond those listed.
    pub more_errors: usize,
    /// On a check, when this exact file was imported before (`Some(None)` when it was not).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[allow(clippy::option_option)] // absent, null and a value are three answers
    pub imported_before: Option<Option<ImportedBefore>>,
}

/// What a planner has found so far: what to add, what the institution already had, and what is wrong.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Planned<T> {
    /// What to add.
    pub to_add: Vec<T>,
    /// Rows whose record was already there.
    pub already_there: usize,
    /// What is wrong.
    pub problems: Vec<RowProblem>,
}

impl<T> Default for Planned<T> {
    fn default() -> Self {
        Self {
            to_add: Vec::new(),
            already_there: 0,
            problems: Vec::new(),
        }
    }
}

/// The rows of a request, or the sentence that says what is wrong with the request itself.
///
/// # Errors
///
/// "There are no rows to import." for no rows, or "Import at most N things at a time.".
///
/// ```
/// use domain_operations::bulk::require_rows;
/// use serde_json::json;
///
/// assert_eq!(require_rows(&json!([]), 3, "books").unwrap_err(), "There are no rows to import.");
/// assert_eq!(require_rows(&json!([1, 2, 3, 4]), 3, "books").unwrap_err(), "Import at most 3 books at a time.");
/// assert_eq!(require_rows(&json!([1]), 3, "books").unwrap().len(), 1);
/// ```
pub fn require_rows<'a>(raw: &'a Value, max: usize, noun: &str) -> Result<&'a [Value], String> {
    match raw.as_array() {
        Some(rows) if !rows.is_empty() => {
            if rows.len() > max {
                Err(format!("Import at most {max} {noun} at a time."))
            } else {
                Ok(rows)
            }
        }
        _ => Err("There are no rows to import.".to_owned()),
    }
}

/// The report for a file: problems in line order, those past the limit counted, and the row counts.
#[must_use]
pub fn report_of(
    dry_run: bool,
    total: usize,
    counts: (usize, usize, usize),
    problems: Vec<RowProblem>,
) -> ImportReport {
    report_listing(dry_run, total, counts, problems, ERRORS_LISTED)
}

/// As [`report_of`], listing at most `listed` problems (the student import lists 200).
#[must_use]
pub fn report_listing(
    dry_run: bool,
    total: usize,
    counts: (usize, usize, usize),
    mut problems: Vec<RowProblem>,
    listed: usize,
) -> ImportReport {
    problems.sort_by_key(|p| p.line);
    let more_errors = problems.len().saturating_sub(listed);
    problems.truncate(listed);
    ImportReport {
        dry_run,
        total,
        valid: counts.0,
        to_add: counts.1,
        created: 0,
        already_there: counts.2,
        errors: problems,
        more_errors,
        imported_before: None,
    }
}

/// Finds the rows that repeat a value an earlier row, or something already stored, has. The first
/// row to use a value keeps it; later ones are problems. Matching ignores case and stray spaces.
///
/// ```
/// use std::collections::HashSet;
/// use domain_operations::bulk::refuse_repeats;
///
/// let rows = vec![(1, "Maths"), (2, "maths "), (3, "Art")];
/// let (kept, problems) = refuse_repeats(
///     rows, |r| r.0, |r| Some(r.1.to_owned()), &HashSet::new(), |v| format!("{v} is listed twice."),
/// );
/// assert_eq!(kept.len(), 2);
/// assert_eq!(problems[0].message, "maths is listed twice.");
/// ```
pub fn refuse_repeats<R>(
    rows: Vec<R>,
    line_of: impl Fn(&R) -> i64,
    value_of: impl Fn(&R) -> Option<String>,
    already_used: &HashSet<String>,
    message: impl Fn(&str) -> String,
) -> (Vec<R>, Vec<RowProblem>) {
    let mut seen = already_used.clone();
    let (mut kept, mut problems) = (Vec::new(), Vec::new());
    for row in rows {
        let value = value_of(&row);
        let value = value.as_deref().map(trim).filter(|v| !v.is_empty());
        let Some(value) = value else {
            kept.push(row);
            continue;
        };
        if seen.insert(value.to_lowercase()) {
            kept.push(row);
        } else {
            problems.push(RowProblem {
                line: line_of(&row),
                message: message(value),
            });
        }
    }
    (kept, problems)
}

/// What looking a class up by the name a cell gives came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClassFind {
    /// Exactly one class fits: its id.
    One(String),
    /// None fits.
    Missing,
    /// More than one fits.
    Ambiguous,
}

/// The class a cell names: `Some(Some(id))`, `Some(None)` for a blank cell, or `None` when the cell
/// is wrong, in which case the problem is added to `problems`. `leave_out` finishes the sentence
/// for a missing class with what the person can do instead (", or leave it blank").
#[allow(clippy::option_option)] // blank and wrong are different answers
pub fn class_named(
    name: &str,
    find: &dyn Fn(&str) -> ClassFind,
    line: i64,
    problems: &mut Vec<RowProblem>,
    leave_out: &str,
) -> Option<Option<String>> {
    if name.is_empty() {
        return Some(None);
    }
    let shown = escape_braces(name);
    let message = match find(name) {
        ClassFind::One(id) => return Some(Some(id)),
        ClassFind::Ambiguous => {
            format!("\"{shown}\" fits more than one {{group}}; write the whole {{group}} name.")
        }
        ClassFind::Missing => {
            format!(
                "{{Group}} \"{shown}\" is not in this {{institution}}. Add it first{leave_out}."
            )
        }
    };
    problems.push(RowProblem { line, message });
    None
}

/// The student a row's number names, or `None` when no one has it, in which case the problem is
/// added to `problems`. `students` is keyed by admission number in lower case.
pub fn student_numbered(
    students: &HashMap<String, String>,
    admission_number: &str,
    line: i64,
    problems: &mut Vec<RowProblem>,
) -> Option<String> {
    let found = students.get(&admission_number.to_lowercase()).cloned();
    if found.is_none() {
        problems.push(RowProblem {
            line,
            message: format!(
                "No {{person}} has the {{idNumber}} {}. Add the {{person.many}} first.",
                escape_braces(admission_number)
            ),
        });
    }
    found
}
