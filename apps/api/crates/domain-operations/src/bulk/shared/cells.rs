//! One cell of a row, read the way `import-source.ts` and `loose-text.ts` read it.

use domain_core::{
    loose::{Reading, parse_date, parse_email, parse_phone},
    text::{clean_text, js_number},
};
use serde::Serialize;
use serde_json::{Map, Value};

/// What is wrong with one row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RowProblem {
    /// The row's line in the spreadsheet.
    pub line: i64,
    /// The sentence (a template).
    pub message: String,
}

/// The cells of one raw row. A row that is not an object (a number, text, a list, `null`) has no
/// cells, so every field of it reads as blank.
#[derive(Debug, Clone, Copy)]
pub struct Cells<'a>(Option<&'a Map<String, Value>>);

/// JavaScript's `String(number)`: whole numbers without a fraction, an exponent from 1e21 and below
/// 1e-6.
///
/// ```
/// use domain_operations::bulk::js_number_string;
///
/// assert_eq!(js_number_string(9_876_543_210.0), "9876543210");
/// assert_eq!(js_number_string(1.5), "1.5");
/// assert_eq!(js_number_string(1e21), "1e+21");
/// assert_eq!(js_number_string(1.5e-7), "1.5e-7");
/// assert_eq!(js_number_string(-0.0), "0");
/// ```
#[must_use]
pub fn js_number_string(n: f64) -> String {
    if n == 0.0 {
        return "0".to_owned();
    }
    if !n.is_finite() {
        return if n.is_nan() {
            "NaN".to_owned()
        } else if n > 0.0 {
            "Infinity".to_owned()
        } else {
            "-Infinity".to_owned()
        };
    }
    let magnitude = n.abs();
    if (1e-6..1e21).contains(&magnitude) {
        return format!("{n}");
    }
    let text = format!("{n:e}");
    match text.split_once('e') {
        Some((mantissa, exponent)) if !exponent.starts_with('-') => {
            format!("{mantissa}e+{exponent}")
        }
        _ => text,
    }
}

/// JavaScript's `Number(value)` for what a JSON cell can hold.
fn js_number_of(value: &Value) -> f64 {
    match value {
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(text) => {
            let trimmed = text.trim_matches(domain_core::text::is_js_space);
            match trimmed {
                "Infinity" | "+Infinity" => f64::INFINITY,
                "-Infinity" => f64::NEG_INFINITY,
                _ => js_number(trimmed).unwrap_or(f64::NAN),
            }
        }
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::Null => 0.0,
        Value::Object(_) => f64::NAN,
        Value::Array(items) => match items.as_slice() {
            [] => 0.0,
            [one] => match one {
                Value::Null => 0.0,
                Value::Bool(_) | Value::Object(_) => f64::NAN,
                other => js_number_of(other),
            },
            _ => f64::NAN,
        },
    }
}

/// The row as cells, and the line it came from: its own `line` cell when that reads as a whole
/// number above zero, else its place in the file (from 1).
///
/// # Differs from the legacy
///
/// A `line` above 2^53 (a number the legacy kept as a float, `1e+20`) is ignored here and the row's
/// place in the file is used, because a line is a whole number a person reads.
///
/// ```
/// use domain_operations::bulk::read_source;
/// use serde_json::json;
///
/// assert_eq!(read_source(&json!({"line": "7"}), 0).1, 7);
/// assert_eq!(read_source(&json!({"line": 0}), 4).1, 5);
/// assert_eq!(read_source(&json!(null), 2).1, 3);
/// ```
#[must_use]
pub fn read_source(raw: &Value, index: usize) -> (Cells<'_>, i64) {
    let map = raw.as_object();
    let from_file = i64::try_from(index).map_or(i64::MAX, |i| i + 1);
    let line = map
        .and_then(|m| m.get("line"))
        .map(js_number_of)
        .filter(|n| n.fract() == 0.0 && *n > 0.0 && *n <= 9_007_199_254_740_992.0)
        .map_or(from_file, |n| {
            #[allow(clippy::cast_possible_truncation)]
            let line = n as i64;
            line
        });
    (Cells(map), line)
}

impl<'a> Cells<'a> {
    /// The raw cell.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&'a Value> {
        self.0.and_then(|m| m.get(key))
    }

    /// The cell as text for the readers that take a string or a number (`typeof input === "string"
    /// ? input : typeof input === "number" ? String(input) : ""`).
    #[must_use]
    pub fn text(&self, key: &str) -> String {
        match self.get(key) {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Number(n)) => js_number_string(n.as_f64().unwrap_or(f64::NAN)),
            _ => String::new(),
        }
    }

    /// The cell as a string only (`typeof input === "string" ? input : ""`).
    #[must_use]
    pub fn string(&self, key: &str) -> &'a str {
        self.get(key).and_then(Value::as_str).unwrap_or_default()
    }

    /// One cell as clean text, cut to `max` characters (`field`).
    #[must_use]
    pub fn field(&self, key: &str, max: usize) -> String {
        clean_text(&self.text(key), max)
    }

    /// A phone cell: `Some("")` blank, `Some(digits)`, `None` when filled in but not a phone
    /// number (`parsePhone`).
    #[must_use]
    pub fn phone(&self, key: &str) -> Option<String> {
        match parse_phone(&self.text(key)) {
            Reading::Blank => Some(String::new()),
            Reading::Value(v) => Some(v),
            Reading::Unreadable => None,
        }
    }

    /// An email cell: `Some("")` blank, `Some(address)`, `None` when it is not an address
    /// (`parseEmail`).
    #[must_use]
    pub fn email(&self, key: &str) -> Option<String> {
        match self.get(key) {
            Some(Value::String(text)) => match parse_email(text) {
                Reading::Blank => Some(String::new()),
                Reading::Value(v) => Some(v),
                Reading::Unreadable => None,
            },
            _ => Some(String::new()),
        }
    }

    /// A cell that must be a calendar date: blank is fine (`Ok(None)`), a filled cell that is not a
    /// date is the sentence to show (`dateCell`). `year` is the current year.
    ///
    /// # Errors
    ///
    /// The sentence for a cell that is filled in but is not a date.
    pub fn date(&self, key: &str, label: &str, year: i64) -> Result<Option<String>, String> {
        let typed = self.field(key, 30);
        match parse_date(&typed, year) {
            Reading::Blank => Ok(None),
            Reading::Value(day) => Ok(Some(day)),
            Reading::Unreadable => Err(format!(
                "{label} \"{typed}\" is not a date (use DD/MM/YYYY)."
            )),
        }
    }
}

/// A gender as people write it: `Some(None)` blank, `Some(Some(gender))`, `None` not understood
/// (`parseGender`).
///
/// # Differs from the legacy
///
/// The legacy looked the word up in a plain object, so `constructor` and `__proto__` found a
/// function and passed as a gender. Here only the listed words are genders.
///
/// ```
/// use domain_operations::bulk::parse_gender;
///
/// assert_eq!(parse_gender("Girl"), Some(Some("female")));
/// assert_eq!(parse_gender(""), Some(None));
/// assert_eq!(parse_gender("constructor"), None);
/// ```
#[must_use]
#[allow(clippy::option_option)] // blank and unreadable are different answers
pub fn parse_gender(input: &str) -> Option<Option<&'static str>> {
    let text = crate::js::trim(input).to_lowercase();
    Some(Some(match text.as_str() {
        "" => return Some(None),
        "male" | "m" | "boy" | "man" => "male",
        "female" | "f" | "girl" | "woman" => "female",
        "other" | "o" | "transgender" | "non-binary" | "nonbinary" => "other",
        _ => return None,
    }))
}

/// A guardian's relation as people write it; a missing one is a plain guardian and an unknown one
/// is `other` (`parseRelation`).
///
/// # Differs from the legacy
///
/// As [`parse_gender`]: `constructor` is `other`, as any unlisted word is.
///
/// ```
/// use domain_operations::bulk::parse_relation;
///
/// assert_eq!(parse_relation("Mum"), "mother");
/// assert_eq!(parse_relation(""), "guardian");
/// assert_eq!(parse_relation("uncle"), "other");
/// ```
#[must_use]
pub fn parse_relation(input: &str) -> &'static str {
    match crate::js::trim(input).to_lowercase().as_str() {
        "" | "guardian" | "parent" => "guardian",
        "father" | "dad" | "papa" => "father",
        "mother" | "mom" | "mum" | "mummy" => "mother",
        _ => "other",
    }
}

/// Splits "Rahul Kumar Sharma" into the given names and the family name after the last space.
///
/// ```
/// use domain_operations::bulk::split_full_name;
///
/// assert_eq!(split_full_name("Rahul Kumar Sharma"), ("Rahul Kumar".into(), "Sharma".into()));
/// assert_eq!(split_full_name("Rahul"), ("Rahul".into(), String::new()));
/// ```
#[must_use]
pub fn split_full_name(full_name: &str) -> (String, String) {
    let text = clean_text(full_name, 120);
    match text.rfind(' ') {
        None => (text, String::new()),
        Some(cut) => (
            text.get(..cut).unwrap_or_default().to_owned(),
            text.get(cut + 1..).unwrap_or_default().to_owned(),
        ),
    }
}

/// A person in a spreadsheet: a name, a gender and a date of birth.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonCells {
    /// Given names.
    pub first_name: String,
    /// Family name.
    pub last_name: String,
    /// `male`, `female`, `other` or blank.
    pub gender: Option<&'static str>,
    /// `YYYY-MM-DD` or blank.
    pub date_of_birth: Option<String>,
}

/// What every person in a spreadsheet has: a name, a gender and a date of birth. A row with no name,
/// or with a gender or date that is filled in but not understood, is a problem (`personCells`).
///
/// # Errors
///
/// The sentence for the first cell that is wrong.
pub fn person_cells(cells: &Cells<'_>, year: i64) -> Result<PersonCells, String> {
    let (mut first_name, mut last_name) =
        (cells.field("firstName", 80), cells.field("lastName", 80));
    if first_name.is_empty() && last_name.is_empty() {
        (first_name, last_name) = split_full_name(&cells.field("fullName", 160));
    }
    if first_name.is_empty() {
        return Err("The name is missing.".to_owned());
    }
    let gender = parse_gender(&cells.field("gender", 20)).ok_or_else(|| {
        format!(
            "Gender \"{}\" is not male, female or other.",
            cells.field("gender", 20)
        )
    })?;
    let date_of_birth = cells.date("dateOfBirth", "Date of birth", year)?;
    Ok(PersonCells {
        first_name,
        last_name,
        gender,
        date_of_birth,
    })
}
