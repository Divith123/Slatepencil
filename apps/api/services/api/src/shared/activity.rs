//! The timeline entry that records who did what to a record.
//!
//! The legacy wrote these after the change had committed and swallowed a failure to write one. Here
//! the entry is part of the transaction that makes the change: written with it or not at all.

use domain_core::text::escape_braces;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::extract::access::Access;

/// One entry on a record's timeline.
#[derive(Debug)]
pub struct Entry<'a> {
    /// What kind of record: `student`, `staff`, …
    pub target_type: &'a str,
    /// Which one.
    pub target_id: &'a str,
    /// A dotted name the screen picks an icon by: `fee.paid`.
    pub kind: &'a str,
    /// What was done, without the doer, as a template: values a person typed must already be passed
    /// through [`esc`] so a brace in a name is never read as a `{concept}`.
    pub summary: String,
    /// Machine-readable facts for the screen to link with.
    pub details: Value,
}

/// Makes text a person typed safe to put inside a template.
#[must_use]
pub fn esc(text: &str) -> String {
    escape_braces(text)
}

/// Writes the entry in the caller's transaction.
///
/// # Errors
///
/// The database error; the caller's transaction should roll back with it.
pub async fn log(
    conn: &mut PgConnection,
    actor: &Access,
    entry: &Entry<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into record_activity (id, workspace_id, target_type, target_id, kind, summary, details, actor_id, actor_name)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&actor.workspace_id)
    .bind(entry.target_type)
    .bind(entry.target_id)
    .bind(entry.kind)
    .bind(&entry.summary)
    .bind(sqlx::types::Json(&entry.details))
    .bind(&actor.member_id)
    .bind(&actor.user.name)
    .execute(conn)
    .await?;
    Ok(())
}
