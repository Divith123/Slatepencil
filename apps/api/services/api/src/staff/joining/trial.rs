//! Rehearsing the staff import: the rows of a download run through the same planning as a check,
//! in the pieces a person importing the file would send, and nothing is written.

use domain_campus::staff::STAFF_IMPORT_MAX_ROWS;
use persistence::tenant::TenantTx;
use serde_json::Value;

use crate::staff::joining::import::plan;
use crate::{bulk::Trial, error::AppError, extract::access::Access, state::AppState};

/// What the staff import would do with these rows.
///
/// # Errors
///
/// The database error.
pub(crate) async fn rehearse(
    state: &AppState,
    access: &Access,
    rows: &[Value],
) -> Result<Trial, AppError> {
    let mut trial = Trial::default();
    for piece in rows.chunks(STAFF_IMPORT_MAX_ROWS) {
        let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
        let conn = tx.conn();
        let year: i64 =
            sqlx::query_scalar("select extract(year from now() at time zone 'utc')::bigint")
                .fetch_one(&mut *conn)
                .await?;
        let planned = plan(conn, &access.workspace_id, piece, year).await?;
        trial.would_add += planned.usable.len();
        trial.would_refuse += planned.problems.len();
        trial.findings.extend(
            planned
                .problems
                .into_iter()
                .map(|p| (i64::try_from(p.line).unwrap_or(i64::MAX), p.message)),
        );
    }
    Ok(trial)
}
