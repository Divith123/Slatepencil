//! The cards' own log: what was issued, replaced, withdrawn, printed or changed.

use sqlx::PgConnection;
use uuid::Uuid;

use crate::extract::access::Access;

/// Writes one line of the cards' log, inside the transaction of the thing it records, so the log
/// can neither miss something that happened nor describe something that was rolled back. The
/// summary is a sentence for a person: the card and whose it is, and what was done.
///
/// # Errors
///
/// The database error; the caller's transaction should roll back with it.
pub(in crate::cards) async fn log_event(
    conn: &mut PgConnection,
    access: &Access,
    day: &str,
    kind: &str,
    summary: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into card_event (id, workspace_id, day, at, kind, summary, actor_id, actor_name)
         values ($1, $2, $3::date, now() at time zone 'utc', $4, $5, $6, $7)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&access.workspace_id)
    .bind(day)
    .bind(kind)
    .bind(summary)
    .bind(&access.user.id)
    .bind(&access.user.name)
    .execute(conn)
    .await?;
    Ok(())
}
