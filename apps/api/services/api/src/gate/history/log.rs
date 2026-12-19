//! The security log of the gate.

use sqlx::PgConnection;
use uuid::Uuid;

use crate::extract::access::Access;
use crate::gate::clock::STAMP;

/// Writes one line of the security log. It is called inside the transaction of the thing it
/// records, so the log can neither miss something that happened nor describe something that was
/// rolled back. The summary is a sentence for a person: who, and what. It names the child and the
/// other person, and carries no grades, fees or health.
///
/// # Errors
///
/// The database error; the caller's transaction should roll back with it.
pub(in crate::gate) async fn log_event(
    conn: &mut PgConnection,
    access: &Access,
    kind: &str,
    summary: &str,
    student_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into gate_event (id, workspace_id, at, kind, summary, student_id, actor_id, actor_name)
         values ($1, $2, {STAMP}, $3, $4, $5, $6, $7)"
    )))
    .bind(Uuid::new_v4().to_string())
    .bind(&access.workspace_id)
    .bind(kind)
    .bind(summary)
    .bind(student_id)
    .bind(&access.user.id)
    .bind(&access.user.name)
    .execute(conn)
    .await?;
    Ok(())
}
