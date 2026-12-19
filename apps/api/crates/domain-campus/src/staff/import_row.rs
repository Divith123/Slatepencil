//! One spreadsheet row, already mapped to our field names, read into a staff member to add.

use domain_core::{
    loose::{Reading, parse_date, parse_email, parse_phone},
    text::{clean_text, is_js_space, js_number},
};
use serde::Serialize;
use serde_json::Value;

use super::fields::{parse_category, parse_gender, parse_status};

/// The most rows one staff import takes.
pub const STAFF_IMPORT_MAX_ROWS: usize = 2000;

/// A staff member read from a row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportedStaff {
    /// The row's line in the spreadsheet, for messages.
    pub line: usize,
    /// Given names.
    pub first_name: String,
    /// Family name.
    pub last_name: String,
    /// The institution's own number for them.
    pub employee_id: Option<String>,
    /// `teaching`, `administrative` or `support`.
    pub category: &'static str,
    /// The title they hold.
    pub designation: String,
    /// The team they sit in.
    pub department: String,
    /// `male`, `female` or `other`.
    pub gender: Option<&'static str>,
    /// `YYYY-MM-DD`.
    pub date_of_birth: Option<String>,
    /// `YYYY-MM-DD`.
    pub joined_on: Option<String>,
    /// Digits and a leading `+`, or empty.
    pub phone: String,
    /// Lower-cased, or empty.
    pub email: String,
    /// Where they live.
    pub address: String,
    /// What they studied.
    pub qualification: String,
    /// `active`, `on-leave` or `left`.
    pub status: &'static str,
}

/// A row read, or what is wrong with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowRead {
    /// A staff member to add.
    Staff(Box<ImportedStaff>),
    /// The row cannot be read.
    Problem {
        /// Its line in the spreadsheet.
        line: usize,
        /// What is wrong, for the person who made the sheet.
        message: String,
    },
}

/// A cell as the legacy `cleanText` read it: text as it is, a number as JavaScript writes it,
/// anything else as nothing.
fn cell_text(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Number(number)) => number.to_string(),
        _ => String::new(),
    }
}

fn field(source: &serde_json::Map<String, Value>, key: &str, max: usize) -> String {
    clean_text(&cell_text(source.get(key)), max)
}

/// JavaScript's `Number(value)` for the cells a `line` can arrive in.
fn js_line(value: Option<&Value>) -> f64 {
    match value {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => js_number(s.trim_matches(is_js_space)).unwrap_or(f64::NAN),
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Null) => 0.0,
        None | Some(_) => f64::NAN,
    }
}

/// Splits `Rahul Kumar Sharma` into the given names and the family name after the last space.
fn split_full_name(full: &str) -> (String, String) {
    let text = clean_text(full, 120);
    match text.rfind(' ') {
        None => (text, String::new()),
        Some(cut) => (
            text.get(..cut).unwrap_or_default().to_owned(),
            text.get(cut + 1..).unwrap_or_default().to_owned(),
        ),
    }
}

fn date_cell(
    source: &serde_json::Map<String, Value>,
    key: &str,
    label: &str,
    year: i64,
) -> Result<Option<String>, String> {
    let text = field(source, key, 30);
    match parse_date(&text, year) {
        Reading::Blank => Ok(None),
        Reading::Value(day) => Ok(Some(day)),
        Reading::Unreadable => Err(format!(
            "{label} \"{text}\" is not a date (use DD/MM/YYYY)."
        )),
    }
}

/// Reads row number `index` (from 0) of a sheet. `current_year` bounds the latest date accepted
/// at next year. Blank cells are fine; a cell that is filled in but not understood is not.
///
/// # Differs from the legacy
///
/// A `line` given as a list was read by JavaScript as its text; here it is not a number, so the
/// row keeps its position in the sheet.
///
/// ```
/// use domain_campus::staff::{RowRead, parse_staff_row};
/// use serde_json::json;
///
/// let RowRead::Staff(row) = parse_staff_row(&json!({"fullName": "Meera Iyer", "status": "on leave"}), 3, 2026) else {
///     panic!("a readable row");
/// };
/// assert_eq!((row.line, row.first_name.as_str(), row.last_name.as_str(), row.status), (4, "Meera", "Iyer", "on-leave"));
/// assert!(matches!(parse_staff_row(&json!({}), 0, 2026), RowRead::Problem { line: 1, .. }));
/// ```
#[must_use]
pub fn parse_staff_row(raw: &Value, index: usize, current_year: i64) -> RowRead {
    let empty = serde_json::Map::new();
    let source = raw.as_object().unwrap_or(&empty);
    let given = js_line(source.get("line"));
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let line = if given.fract() == 0.0 && given > 0.0 && given < 9.0e15 {
        given as usize
    } else {
        index + 1
    };
    let fail = |message: String| RowRead::Problem { line, message };

    let mut first_name = field(source, "firstName", 80);
    let mut last_name = field(source, "lastName", 80);
    if first_name.is_empty() && last_name.is_empty() {
        (first_name, last_name) = split_full_name(&field(source, "fullName", 160));
    }
    if first_name.is_empty() {
        return fail("The name is missing.".to_owned());
    }
    let gender_text = field(source, "gender", 20);
    let Ok(gender) = parse_gender(&gender_text) else {
        return fail(format!(
            "Gender \"{gender_text}\" is not male, female or other."
        ));
    };
    let date_of_birth = match date_cell(source, "dateOfBirth", "Date of birth", current_year) {
        Ok(day) => day,
        Err(message) => return fail(message),
    };
    let category_text = field(source, "category", 40);
    let Ok(category) = parse_category(&category_text) else {
        return fail(format!(
            "Type of work \"{category_text}\" is not teaching, administrative or support."
        ));
    };
    let status_text = field(source, "status", 40);
    let Ok(status) = parse_status(&status_text) else {
        return fail(format!(
            "Status \"{status_text}\" is not active, on leave or left."
        ));
    };
    let joined_on = match date_cell(source, "joinedOn", "Joining date", current_year) {
        Ok(day) => day,
        Err(message) => return fail(message),
    };
    let phone = match parse_phone(&cell_text(source.get("phone"))) {
        Reading::Blank => String::new(),
        Reading::Value(phone) => phone,
        Reading::Unreadable => return fail("The phone number is not valid.".to_owned()),
    };
    let email_cell = match source.get("email") {
        Some(Value::String(text)) => text.as_str(),
        _ => "",
    };
    let email = match parse_email(email_cell) {
        Reading::Blank => String::new(),
        Reading::Value(email) => email,
        Reading::Unreadable => return fail("The email address is not valid.".to_owned()),
    };
    RowRead::Staff(Box::new(ImportedStaff {
        line,
        first_name,
        last_name,
        employee_id: Some(field(source, "employeeId", 40)).filter(|id| !id.is_empty()),
        category: category.unwrap_or("teaching"),
        designation: field(source, "designation", 80),
        department: field(source, "department", 80),
        gender,
        date_of_birth,
        joined_on,
        phone,
        email,
        address: field(source, "address", 500),
        qualification: field(source, "qualification", 160),
        status: status.unwrap_or("active"),
    }))
}
