//! Writing one entry of the log.

use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// One change to who can get in.
#[derive(Debug)]
pub struct Event<'a> {
    /// `member.role-changed`, `invitation.sent`, …
    pub kind: &'a str,
    /// What was done, without the doer: "changed Asha's role from Teacher to Accountant".
    pub summary: String,
    /// Machine-readable facts.
    pub details: Value,
    /// The account that did it; it stays after they leave.
    pub actor_id: Option<&'a str>,
    /// Their name, copied.
    pub actor_name: &'a str,
}

/// Writes the entry in the caller's transaction, so the change and its entry stand or fall
/// together: an access change whose entry cannot be written does not happen. The time is set here,
/// in UTC, not by the session's time zone.
///
/// # Errors
///
/// The database error; the caller's transaction should roll back with it.
pub async fn record(
    conn: &mut PgConnection,
    workspace_id: &str,
    event: &Event<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into security_event (id, workspace_id, kind, summary, details, actor_id, actor_name, created_at)
         values ($1, $2, $3, $4, $5, $6, $7, now() at time zone 'utc')",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(workspace_id)
    .bind(event.kind)
    .bind(&event.summary)
    .bind(sqlx::types::Json(&event.details))
    .bind(event.actor_id)
    .bind(event.actor_name)
    .execute(conn)
    .await?;
    Ok(())
}
