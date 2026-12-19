//! The readers of the small imports: subjects, books and bus seats.

use domain_core::text::js_number;
use serde::Serialize;
use serde_json::Value;

use crate::bulk::shared::cells::{RowProblem, read_source};
use crate::js::len;

/// The most subjects in one file.
pub const SUBJECTS_MAX_ROWS: usize = 300;
/// The most books in one file.
pub const BOOKS_MAX_ROWS: usize = 300;
/// The most seats in one file.
pub const TRANSPORT_MAX_ROWS: usize = 2000;

const SUBJECT_NAME_MAX: usize = 60;
const SUBJECT_CODE_MAX: usize = 12;

fn fail<T>(line: i64, message: impl Into<String>) -> Result<T, RowProblem> {
    Err(RowProblem {
        line,
        message: message.into(),
    })
}

/// One subject of the file, with the short code the institution goes by.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedSubjectRow {
    /// The row's line.
    pub line: i64,
    /// The subject's name.
    pub name: String,
    /// Its short code, or empty.
    pub code: String,
}

/// A row of the subjects file: the name is required, the short code is optional.
///
/// # Errors
///
/// The row's line and the sentence that says what is wrong.
///
/// ```
/// use domain_operations::bulk::subject_row;
/// use serde_json::json;
///
/// let row = subject_row(&json!({"name": " Maths ", "code": "MA"}), 0).unwrap();
/// assert_eq!((row.name.as_str(), row.code.as_str()), ("Maths", "MA"));
/// assert!(subject_row(&json!({}), 0).is_err());
/// ```
pub fn subject_row(raw: &Value, index: usize) -> Result<ParsedSubjectRow, RowProblem> {
    let (cells, line) = read_source(raw, index);
    let name = cells.field("name", 200);
    if name.is_empty() {
        return fail(line, "The {subject} name is missing.");
    }
    if len(&name) > SUBJECT_NAME_MAX {
        return fail(
            line,
            format!("The {{subject}} name is over {SUBJECT_NAME_MAX} characters."),
        );
    }
    let code = cells.field("code", 100);
    if len(&code) > SUBJECT_CODE_MAX {
        return fail(
            line,
            format!("The short code is over {SUBJECT_CODE_MAX} characters."),
        );
    }
    Ok(ParsedSubjectRow { line, name, code })
}

const CATEGORIES: [&str; 5] = [
    "textbook",
    "reference",
    "fiction",
    "non-fiction",
    "competition",
];

/// A word as a person writes it, in lower case with hyphens, underscores and runs of spaces turned
/// into single spaces. Not trimmed after the change, as the legacy did not.
///
/// ```
/// use domain_operations::bulk::loose_words;
///
/// assert_eq!(loose_words(" Non_Fiction "), "non fiction");
/// assert_eq!(loose_words("-a-"), " a ");
/// assert_eq!(loose_words("pre--primary"), "pre primary");
/// ```
pub fn loose_words(text: &str) -> String {
    let lower = crate::js::trim(text).to_lowercase();
    let mut spaced = String::with_capacity(lower.len());
    let mut in_run = false;
    for c in lower.chars() {
        if matches!(c, '-' | '_') {
            if !in_run {
                spaced.push(' ');
            }
            in_run = true;
        } else {
            in_run = false;
            spaced.push(c);
        }
    }
    let mut out = String::with_capacity(spaced.len());
    let mut after_space = false;
    for c in spaced.chars() {
        if domain_core::text::is_js_space(c) {
            if !after_space {
                out.push(' ');
            }
            after_space = true;
        } else {
            after_space = false;
            out.push(c);
        }
    }
    out
}

fn read_category(text: &str) -> Option<&'static str> {
    let typed = loose_words(text);
    if typed.is_empty() {
        return None;
    }
    let word = if typed == "non fiction" {
        "non-fiction"
    } else {
        typed.as_str()
    };
    CATEGORIES.iter().find(|c| **c == word).copied()
}

/// One book of the file: the title is required, the rest are not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedBookRow {
    /// The row's line.
    pub line: i64,
    /// The title.
    pub title: String,
    /// The author, or empty.
    pub author: String,
    /// The ISBN, or empty.
    pub isbn: String,
    /// One of the library's categories; `fiction` when the cell names none.
    pub category: &'static str,
    /// Copies the library owns.
    pub copies: i64,
}

/// A row of the books file.
///
/// # Errors
///
/// The row's line and the sentence that says what is wrong.
///
/// ```
/// use domain_operations::bulk::book_row;
/// use serde_json::json;
///
/// let row = book_row(&json!({"title": "Emma", "category": "Non Fiction", "copies": "3"}), 0).unwrap();
/// assert_eq!((row.category, row.copies), ("non-fiction", 3));
/// assert!(book_row(&json!({"title": "Emma", "copies": "0"}), 0).is_err());
/// ```
pub fn book_row(raw: &Value, index: usize) -> Result<ParsedBookRow, RowProblem> {
    let (cells, line) = read_source(raw, index);
    let title = cells.field("title", 200);
    if title.is_empty() {
        return fail(line, "The book title is missing.");
    }
    let author = cells.field("author", 120);
    let isbn = cells.field("isbn", 20);
    let category = read_category(&cells.field("category", 40)).unwrap_or("fiction");
    let copies_text = cells.field("copies", 4);
    let copies = if copies_text.is_empty() {
        Some(1.0)
    } else {
        js_number(&copies_text)
    };
    let copies = copies
        .filter(|c| c.fract() == 0.0 && (1.0..=9999.0).contains(c))
        .map(|c| {
            #[allow(clippy::cast_possible_truncation)]
            let whole = c as i64;
            whole
        });
    let Some(copies) = copies else {
        return fail(line, "Copies must be a whole number from 1 to 9999.");
    };
    Ok(ParsedBookRow {
        line,
        title,
        author,
        isbn,
        category,
        copies,
    })
}

/// One seat of the file: a person on a route, getting off at one of its stops.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedTransportRow {
    /// The row's line.
    pub line: i64,
    /// The student's admission number.
    pub admission_number: String,
    /// The route's code, in capitals.
    pub route_code: String,
    /// The stop, or empty.
    pub stop_name: String,
}

/// A row of the seats file.
///
/// # Errors
///
/// The row's line and the sentence that says what is wrong.
///
/// ```
/// use domain_operations::bulk::transport_row;
/// use serde_json::json;
///
/// let row = transport_row(&json!({"admissionNumber": "A1", "routeCode": "r1"}), 0).unwrap();
/// assert_eq!(row.route_code, "R1");
/// ```
pub fn transport_row(raw: &Value, index: usize) -> Result<ParsedTransportRow, RowProblem> {
    let (cells, line) = read_source(raw, index);
    let admission_number = cells.field("admissionNumber", 40);
    if admission_number.is_empty() {
        return fail(line, "The {idNumber} is missing.");
    }
    let route_code = cells.field("routeCode", 20).to_uppercase();
    if route_code.is_empty() {
        return fail(line, "The route code is missing.");
    }
    Ok(ParsedTransportRow {
        line,
        admission_number,
        route_code,
        stop_name: cells.field("stopName", 80),
    })
}
