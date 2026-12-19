//! The steps every spreadsheet import takes, in one place so no kind can skip one: limit and read
//! the rows, set them against what is stored, report, and only then, if this is not a check and
//! there is something to add, write. A file with problems is still written for the rows that are
//! fine; the report says which were left out.
//!
//! A real run is one transaction. It takes the lock on this kind of import first, so two runs of the
//! same kind in one institution never plan against each other's half-written state; it asks the
//! log whether this exact file went in before; it writes; it checks that the database added what
//! the plan promised; and it keeps the log entry beside the records. All of it commits or none.

use std::future::Future;

use api_contract::{ApiError, Problem};
use axum::{
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use domain_operations::bulk::{
    ImportReport, ImportedBefore, RowProblem, file_checksum, report_listing, require_rows,
};
use persistence::tenant::TenantTx;
use serde_json::{Value, json};
use sqlx::PgConnection;

use crate::bulk::engine::ledger::{self, Outcome};
use crate::{error::AppError, extract::access::Access, shared::trace, state::AppState};

/// The code a refused repeat carries (`IMPORT_REPEATED`).
pub const IMPORT_REPEATED: &str = "import-repeated";

/// Why a run failed: an ordinary problem, or a file that went in before.
#[derive(Debug)]
pub enum Failure {
    /// Any other problem.
    App(AppError),
    /// This exact file was imported before; the answer names when, so the screen can ask.
    Repeated(ImportedBefore),
}

impl<E: Into<AppError>> From<E> for Failure {
    fn from(error: E) -> Self {
        Self::App(error.into())
    }
}

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        match self {
            Self::App(error) => error.into_response(),
            Self::Repeated(earlier) => {
                let message = format!(
                    "This file was already imported on {} at {} by {}, adding {}. Nothing was added again.",
                    earlier.on, earlier.time, earlier.by_name, earlier.created
                );
                let problem: Problem =
                    ApiError::conflict(IMPORT_REPEATED, message).problem(&trace::current());
                let mut body = serde_json::to_value(&problem).unwrap_or_default();
                if let Some(map) = body.as_object_mut() {
                    map.insert(
                        "before".to_owned(),
                        json!({
                            "created": earlier.created,
                            "byName": earlier.by_name,
                            "on": earlier.on,
                            "time": earlier.time,
                        }),
                    );
                }
                (
                    StatusCode::CONFLICT,
                    [(header::CONTENT_TYPE, api_contract::problem::MEDIA_TYPE)],
                    serde_json::to_vec(&body).unwrap_or_default(),
                )
                    .into_response()
            }
        }
    }
}

/// What a kind of import found when it set the rows against what is stored.
pub struct Planned<P> {
    /// What the write needs.
    pub data: P,
    /// Rows that are fine, once every kind of problem is counted.
    pub valid: usize,
    /// Records the write adds.
    pub to_create: usize,
    /// Rows the write inserts, when that differs from `to_create` (a new class is written with its
    /// sections).
    pub to_write: usize,
    /// Rows whose record is there already.
    pub already_there: usize,
    /// Problems found by checking the rows against each other and against what is stored.
    pub problems: Vec<RowProblem>,
}

/// One kind of import.
pub trait Importer: Sync {
    /// What `setup` read before the rows are (the currency, for amounts).
    type Setup: Send + Sync;
    /// One row, read.
    type Row: Send;
    /// What the plan decided.
    type Plan: Send + Sync;
    /// The kind, as the log names it.
    const KIND: &'static str;
    /// What a row is, plural, for "Import at most N things at a time".
    const NOUN: &'static str;
    /// The most rows in one file.
    const MAX_ROWS: usize;
    /// The sentence when someone else's write collides with this one.
    const RACED: &'static str;
    /// Whether the import goes through the log and refuses a file sent twice.
    const RECORDED: bool = true;
    /// The most problems the report lists.
    const ERRORS_SHOWN: usize = domain_operations::bulk::ERRORS_LISTED;

    /// Reads what the rows need to be read (nothing, mostly).
    fn setup(
        &self,
        conn: &mut PgConnection,
        access: &Access,
    ) -> impl Future<Output = Result<Self::Setup, AppError>> + Send;

    /// Reads row `index`.
    ///
    /// # Errors
    ///
    /// The row's line and the sentence that says what is wrong.
    fn parse(
        &self,
        setup: &Self::Setup,
        raw: &Value,
        index: usize,
        year: i64,
    ) -> Result<Self::Row, RowProblem>;

    /// Sets the rows against what is stored.
    fn plan(
        &self,
        conn: &mut PgConnection,
        access: &Access,
        setup: &Self::Setup,
        rows: Vec<Self::Row>,
    ) -> impl Future<Output = Result<Planned<Self::Plan>, AppError>> + Send;

    /// Adds the records and returns how many rows the database inserted.
    fn write(
        &self,
        conn: &mut PgConnection,
        access: &Access,
        plan: &Self::Plan,
    ) -> impl Future<Output = Result<usize, AppError>> + Send;

    /// Brings the rest of the system in step with what `write` added, as the very last step before
    /// the commit: the finance ledger takes its entries here so the lock it holds is held for as
    /// short a time as possible. Nothing by default.
    fn settle(
        &self,
        _conn: &mut PgConnection,
        _access: &Access,
        _plan: &Self::Plan,
    ) -> impl Future<Output = Result<(), AppError>> + Send {
        async { Ok(()) }
    }
}

/// What a request asked for.
pub struct Request<'a> {
    /// Who asks.
    pub access: &'a Access,
    /// The `rows` value exactly as it was sent, which identifies the file.
    pub rows: &'a Value,
    /// Only check.
    pub dry_run: bool,
    /// Import a file again that was imported before.
    pub repeat: bool,
}

fn raced(error: AppError, sentence: &'static str) -> AppError {
    match error.0 {
        ApiError::Conflict {
            code: "already-exists",
            ..
        } => AppError(ApiError::conflict("already-exists", sentence)),
        other => AppError(other),
    }
}

/// Runs one import and returns its report and the plan it followed.
///
/// # Errors
///
/// 400 for a file with no rows or too many, 409 when this file went in before or someone else
/// added the same thing a moment ago.
pub async fn run<I: Importer>(
    state: &AppState,
    importer: &I,
    request: &Request<'_>,
) -> Result<(ImportReport, I::Plan), Failure> {
    let access = request.access;
    let rows = require_rows(request.rows, I::MAX_ROWS, I::NOUN).map_err(ApiError::invalid)?;
    let year = i64::from(time::OffsetDateTime::now_utc().year());
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let recorded = I::RECORDED && !request.dry_run;
    if recorded {
        ledger::lock(tx.conn(), &access.workspace_id, I::KIND).await?;
    }
    let setup = importer.setup(tx.conn(), access).await?;
    let (mut parsed, mut problems) = (Vec::new(), Vec::new());
    for (index, raw) in rows.iter().enumerate() {
        match importer.parse(&setup, raw, index, year) {
            Ok(row) => parsed.push(row),
            Err(problem) => problems.push(problem),
        }
    }
    let plan = importer.plan(tx.conn(), access, &setup, parsed).await?;
    problems.extend(plan.problems);
    let mut report = report_listing(
        request.dry_run,
        rows.len(),
        (plan.valid, plan.to_create, plan.already_there),
        problems,
        I::ERRORS_SHOWN,
    );
    let checksum = file_checksum(request.rows);
    if request.dry_run {
        if I::RECORDED {
            let before =
                ledger::latest(tx.conn(), &access.workspace_id, I::KIND, &checksum).await?;
            report.imported_before = Some(before);
        }
        return Ok((report, plan.data));
    }
    if plan.to_create == 0 {
        return Ok((report, plan.data));
    }
    if recorded
        && !request.repeat
        && let Some(earlier) =
            ledger::latest(tx.conn(), &access.workspace_id, I::KIND, &checksum).await?
    {
        return Err(Failure::Repeated(earlier));
    }
    let written = importer
        .write(tx.conn(), access, &plan.data)
        .await
        .map_err(|e| raced(e, I::RACED))?;
    if written != plan.to_write {
        tracing::error!(
            kind = I::KIND,
            workspace = %access.workspace_id,
            planned = plan.to_write,
            written,
            "an import wrote a different number of records than the check planned"
        );
        return Err(AppError(ApiError::Internal).into());
    }
    if recorded {
        let outcome = Outcome {
            kind: I::KIND,
            checksum: &checksum,
            row_count: rows.len(),
            created: written,
            already_there: report.already_there,
            left_out: report.errors.len() + report.more_errors,
        };
        ledger::record(tx.conn(), access, &outcome).await?;
    }
    importer.settle(tx.conn(), access, &plan.data).await?;
    tx.commit().await?;
    report.created = plan.to_create;
    Ok((report, plan.data))
}
