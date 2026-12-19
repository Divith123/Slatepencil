//! Who may own a key or a webhook: the institution's team, never a parent.

use api_contract::ApiError;
use sqlx::PgConnection;

use crate::error::AppError;

/// Whether `id` is a member of this institution's team (anyone but a parent).
async fn on_team(conn: &mut PgConnection, workspace: &str, id: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "select exists (select 1 from workspace_member where id = $1 and workspace_id = $2 and role <> 'guardian')",
    )
    .bind(id)
    .bind(workspace)
    .fetch_one(conn)
    .await
}

/// The owner a request names, checked to be on the team; `None` leaves the choice to the caller.
///
/// # Errors
///
/// 400 "Choose someone from the team to own it." for someone who is not on the team.
pub(in crate::integrations) async fn read_owner(
    conn: &mut PgConnection,
    workspace: &str,
    owner: Option<&str>,
) -> Result<Option<String>, AppError> {
    let Some(id) = owner else { return Ok(None) };
    if on_team(conn, workspace, id).await? {
        Ok(Some(id.to_owned()))
    } else {
        Err(ApiError::invalid("Choose someone from the team to own it.").into())
    }
}
