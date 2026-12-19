//! The whole books, for the download of the journal.

use domain_finance::accounting::Events;
use sqlx::PgConnection;

use super::{events::journal_events, input::Period};

/// Every event the journal is made from, over all time: a download holds the whole books, not one
/// period.
///
/// # Errors
///
/// The database error.
pub(crate) async fn all_events(
    conn: &mut PgConnection,
    workspace_id: &str,
) -> Result<Events, sqlx::Error> {
    let everything = Period {
        from: "0001-01-01".to_owned(),
        to: "9999-12-31".to_owned(),
    };
    journal_events(conn, workspace_id, &everything).await
}
