//! Rehearsing an import: the rows of a download run through the import of their list as a check,
//! in the pieces a person importing the file would send, and nothing is written.

use serde_json::Value;

use crate::bulk::{
    adults::people::Guardians,
    engine::run::{self, Failure, Importer, Request},
    school::classes::Classes,
    school::fees::{Dues, Fees},
    simple::Books,
    student_rows::students::Students,
};
use crate::{error::AppError, extract::access::Access, state::AppState};

/// What a rehearsal found.
#[derive(Debug, Default)]
pub(crate) struct Trial {
    /// Rows the import would add as new records.
    pub would_add: usize,
    /// Rows the import would refuse.
    pub would_refuse: usize,
    /// The problems, by the line they would have in the downloaded file.
    pub findings: Vec<(i64, String)>,
}

/// One piece after another, as a person would import them, so the checks do not pile up at once.
async fn in_pieces<I: Importer>(
    state: &AppState,
    access: &Access,
    importer: &I,
    rows: &[Value],
) -> Result<Trial, AppError> {
    let mut trial = Trial::default();
    for piece in rows.chunks(I::MAX_ROWS) {
        let sent = Value::Array(piece.to_vec());
        let request = Request {
            access,
            rows: &sent,
            dry_run: true,
            repeat: false,
        };
        let (report, _) =
            run::run(state, importer, &request)
                .await
                .map_err(|failure| match failure {
                    Failure::App(error) => error,
                    Failure::Repeated(_) => AppError(api_contract::ApiError::Internal),
                })?;
        trial.would_add += report.to_add;
        trial.would_refuse += report.errors.len() + report.more_errors;
        trial
            .findings
            .extend(report.errors.into_iter().map(|p| (p.line, p.message)));
    }
    Ok(trial)
}

/// Runs the rows of a download of `dataset` through that list's own import as a check. `None` for
/// a list whose import is not one of these (the staff import, and the journal, which cannot be
/// brought back in).
///
/// # Errors
///
/// The error of the import that failed.
pub(crate) async fn rehearse(
    state: &AppState,
    access: &Access,
    dataset: &str,
    rows: &[Value],
) -> Result<Option<Trial>, AppError> {
    Ok(Some(match dataset {
        "students" => {
            let importer = Students {
                create_missing: false,
            };
            in_pieces(state, access, &importer, rows).await?
        }
        "guardians" => in_pieces(state, access, &Guardians, rows).await?,
        "classes" => in_pieces(state, access, &Classes, rows).await?,
        "fee-structure" => in_pieces(state, access, &Fees, rows).await?,
        "fee-dues" => in_pieces(state, access, &Dues, rows).await?,
        "books" => in_pieces(state, access, &Books, rows).await?,
        _ => return Ok(None),
    }))
}
