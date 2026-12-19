//! The security log entries a change of access leaves, and the permission to make such a change.

use api_contract::ApiError;
use authz::roles::{can, find_role};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::extract::access::Access;

/// Writes one entry of the security log in the caller's transaction.
///
/// # Errors
///
/// The database error.
pub(crate) async fn record(
    conn: &mut PgConnection,
    access: &Access,
    kind: &str,
    summary: &str,
    details: &Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into security_event (id, workspace_id, kind, summary, details, actor_id, actor_name, created_at)
         values ($1, $2, $3, $4, $5, $6, $7, now() at time zone 'utc')",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&access.workspace_id)
    .bind(kind)
    .bind(summary)
    .bind(sqlx::types::Json(details))
    .bind(&access.user.id)
    .bind(&access.user.name)
    .execute(conn)
    .await?;
    Ok(())
}

/// Refuses a role that may not change who can sign in.
///
/// # Errors
///
/// 403 naming the role and what it may not do.
pub(in crate::staff) fn require_members_permission(
    access: &Access,
    doing: &str,
) -> Result<(), ApiError> {
    if can(&access.role, "settings.members") {
        return Ok(());
    }
    let label = find_role(&access.role).map_or(access.role.as_str(), |r| r.label);
    Err(ApiError::Forbidden(format!(
        "Your role ({label}) cannot {doing}."
    )))
}
