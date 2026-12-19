//! The record of what was done to keys and endpoints, and by whom. It only grows, and an entry is
//! written in the transaction of the change it describes.

use sqlx::PgConnection;
use uuid::Uuid;

use crate::extract::access::Access;
use crate::integrations::model::{Audit, ISO};

/// What an entry is about.
#[derive(Debug, Clone, Copy)]
pub(in crate::integrations) enum Subject {
    /// A key.
    Key,
    /// A webhook.
    Webhook,
}

/// Writes one entry.
///
/// # Errors
///
/// The database error; the caller's transaction should roll back with it.
pub(in crate::integrations) async fn record(
    conn: &mut PgConnection,
    access: &Access,
    subject: Subject,
    (id, name): (&str, &str),
    action: &str,
    detail: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into integration_audit (id, workspace_id, subject, subject_id, subject_name, action, detail, actor_id, actor_name, created_at)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, now() at time zone 'utc')",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&access.workspace_id)
    .bind(match subject {
        Subject::Key => "key",
        Subject::Webhook => "webhook",
    })
    .bind(id)
    .bind(name)
    .bind(action)
    .bind(detail)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(conn)
    .await?;
    Ok(())
}

/// The latest hundred entries of the institution, newest first.
///
/// # Errors
///
/// The database error.
pub(in crate::integrations) async fn recent(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<Vec<Audit>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select id, subject, subject_name, action, actor_name, detail, to_char(created_at, {ISO}) as at
           from integration_audit where workspace_id = $1
          order by created_at desc, id desc limit 100"
    )))
    .bind(workspace)
    .fetch_all(conn)
    .await
}
