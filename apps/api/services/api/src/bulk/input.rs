//! The body of every import (`ImportRowsBody`, and `StudentImportBody` beside it).
//! `tests/parity/platform/platform_dto.rs` holds it to the legacy pipe on seeded bodies.

use api_contract::ApiError;
use serde_json::{Map, Value};

use crate::integrations::fields::{self, Fields};

/// `rows`: `@IsArray @ArrayNotEmpty @ArrayMaxSize(10000)`, each with its own sentence. The one
/// written last is judged first, so anything that is not a list is told the size sentence.
fn rows(_name: &str, raw: Option<&Value>) -> Result<Option<Value>, ApiError> {
    match raw {
        Some(Value::Array(items)) if items.len() > 10_000 => {
            Err(ApiError::invalid("Import at most 10000 rows at a time."))
        }
        Some(Value::Array(items)) if items.is_empty() => {
            Err(ApiError::invalid("There are no rows to import."))
        }
        Some(Value::Array(_)) => Ok(raw.cloned()),
        _ => Err(ApiError::invalid("Import at most 10000 rows at a time.")),
    }
}

const IMPORT: Fields<'static> = &[
    ("rows", rows),
    ("dryRun", fields::boolean),
    ("repeat", fields::boolean),
];
const STUDENTS: Fields<'static> = &[
    ("createMissingClasses", fields::boolean),
    ("rows", rows),
    ("dryRun", fields::boolean),
    ("repeat", fields::boolean),
];

/// What an import was asked to do.
#[derive(Debug)]
pub struct ImportBody {
    /// The rows exactly as sent.
    pub rows: Value,
    /// Only check.
    pub dry_run: bool,
    /// Import a file again that was imported before.
    pub repeat: bool,
    /// Make the classes and sections a row names when they do not exist (students only).
    pub create_missing_classes: bool,
}

fn flag(kept: &Map<String, Value>, name: &str) -> bool {
    kept.get(name).and_then(Value::as_bool) == Some(true)
}

fn read(body: &Value, fields: Fields<'_>) -> Result<ImportBody, ApiError> {
    let kept = fields::run(body, fields)?;
    Ok(ImportBody {
        rows: kept.get("rows").cloned().unwrap_or(Value::Null),
        dry_run: flag(&kept, "dryRun"),
        repeat: flag(&kept, "repeat"),
        create_missing_classes: flag(&kept, "createMissingClasses"),
    })
}

/// A request to import (`ImportRowsBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn import_body(body: &Value) -> Result<ImportBody, ApiError> {
    read(body, IMPORT)
}

/// A request to import students (`StudentImportBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn student_import_body(body: &Value) -> Result<ImportBody, ApiError> {
    read(body, STUDENTS)
}

/// The kept fields of a body, as the pipe leaves them, for the parity test.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn kept_fields(body: &Value, students: bool) -> Result<Value, ApiError> {
    fields::run(body, if students { STUDENTS } else { IMPORT }).map(Value::Object)
}
