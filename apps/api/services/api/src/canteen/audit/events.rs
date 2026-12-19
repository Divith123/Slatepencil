//! The canteen's own log: what was refused, refunded, corrected or changed.

use sqlx::PgConnection;
use uuid::Uuid;

use crate::extract::access::Access;

/// Writes one line of the canteen's log. It is called inside the transaction of the thing it
/// records, so the log can neither miss something that happened nor describe something that was
/// rolled back; only a refused sale, which rolls everything back by design, is written after it.
/// The summary is a sentence for a person to read, naming the student and what was done. It holds
/// no diet note and no figure of anyone's balance.
///
/// # Errors
///
/// The database error; the caller's transaction should roll back with it.
pub(in crate::canteen) async fn log_event(
    conn: &mut PgConnection,
    access: &Access,
    day: &str,
    kind: &str,
    summary: &str,
    student_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into canteen_event (id, workspace_id, day, kind, summary, student_id, at, actor_id, actor_name)
         values ($1, $2, $3::date, $4, $5, $6, now() at time zone 'utc', $7, $8)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&access.workspace_id)
    .bind(day)
    .bind(kind)
    .bind(summary)
    .bind(student_id)
    .bind(&access.user.id)
    .bind(&access.user.name)
    .execute(conn)
    .await?;
    Ok(())
}
