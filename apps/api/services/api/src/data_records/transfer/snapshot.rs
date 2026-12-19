//! Reading one whole list as one moment of the database held it.

use domain_institution::exports::{Cell, MAX_EXPORT_ROWS, checksum, list_too_long};
use sqlx::PgConnection;

use crate::data_records::{context::Context, dataset::Dataset};
use crate::{error::AppError, storage::Failure};

/// A whole list, with the fingerprint a download of it carries.
pub(in crate::data_records) struct Snapshot {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Cell>>,
    /// SHA-256 in hex of the rows as they would be sent.
    pub checksum: String,
}

/// Reads one whole list. Call it in a `repeatable read` transaction, so the count and the rows come
/// from the same moment and cannot disagree because somebody added a student in between; if they
/// ever do, nothing is returned. A list longer than a download holds is refused, not cut short.
///
/// # Errors
///
/// 422 for a list over 50,000 rows; 500 when the rows read are not the rows counted.
pub(in crate::data_records) async fn read_snapshot(
    conn: &mut PgConnection,
    dataset: Dataset,
    context: &Context,
) -> Result<Snapshot, Failure> {
    let total = dataset.count(conn, context).await.map_err(AppError::from)?;
    if total > MAX_EXPORT_ROWS {
        return Err(Failure::unprocessable(list_too_long(total)));
    }
    let rows = dataset.rows(conn, context).await.map_err(AppError::from)?;
    if i64::try_from(rows.len()).ok() != Some(total) {
        tracing::error!(
            dataset = dataset.id(),
            counted = total,
            read = rows.len(),
            "a list was counted and read differently"
        );
        return Err(Failure::failed(
            "The list did not match the database, so nothing was read. Try again.",
        ));
    }
    let columns = dataset.columns(context);
    let checksum = checksum(&columns, &rows);
    Ok(Snapshot {
        columns,
        rows,
        checksum,
    })
}
