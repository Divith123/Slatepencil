//! What an import answers, as the API documents it.

use domain_operations::bulk::{ImportReport, ImportedBefore, RowProblem};
use serde::Serialize;
use utoipa::ToSchema;

/// One row that cannot be added, and why.
#[derive(Debug, Serialize, ToSchema)]
pub struct Problem {
    /// The row's line in the spreadsheet.
    pub line: i64,
    /// The sentence, with `{concept}` placeholders the web app fills in.
    pub message: String,
}

impl From<RowProblem> for Problem {
    fn from(p: RowProblem) -> Self {
        Self {
            line: p.line,
            message: p.message,
        }
    }
}

/// When this exact file was imported before.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Before {
    /// Records that import added.
    pub created: i64,
    /// Who sent it.
    pub by_name: String,
    /// The day, in the institution's own zone.
    pub on: String,
    /// The time of day there.
    pub time: String,
}

impl From<ImportedBefore> for Before {
    fn from(b: ImportedBefore) -> Self {
        Self {
            created: b.created,
            by_name: b.by_name,
            on: b.on,
            time: b.time,
        }
    }
}

/// What a person is told about a file, before or after it is added.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Report {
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
    /// Rows whose record the institution already has; they are left as they are.
    pub already_there: usize,
    /// The first problems, in line order.
    pub errors: Vec<Problem>,
    /// Problems beyond those listed.
    pub more_errors: usize,
    /// On a check, when this exact file was imported before (`null` when it was not).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<Before>)]
    #[allow(clippy::option_option)] // absent, null and a value are three answers
    pub imported_before: Option<Option<Before>>,
}

impl From<ImportReport> for Report {
    fn from(r: ImportReport) -> Self {
        Self {
            dry_run: r.dry_run,
            total: r.total,
            valid: r.valid,
            to_add: r.to_add,
            created: r.created,
            already_there: r.already_there,
            errors: r.errors.into_iter().map(Problem::from).collect(),
            more_errors: r.more_errors,
            imported_before: r.imported_before.map(|b| b.map(Before::from)),
        }
    }
}

/// The classes import's report: how many classes and sections the file adds.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ClassReport {
    /// The usual report.
    #[serde(flatten)]
    pub report: Report,
    /// Classes the file would add.
    pub classes_to_add: usize,
    /// Sections the file would add.
    pub sections_to_add: usize,
}

/// The students import's report: the classes the file would create.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentReport {
    /// The usual report.
    #[serde(flatten)]
    pub report: Report,
    /// Names of the classes the file would create.
    pub classes_to_create: Vec<String>,
}
