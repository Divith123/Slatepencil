//! Answers are kept for the time a form says and then erased. Every read of answers erases what is
//! past its time first, so nothing past its retention is ever served. The fact that a recipient
//! answered stays on the recipient; only the answers go.

use sqlx::PgConnection;

/// Erases the answers to one form whose time is up. Returns how many went.
///
/// # Errors
///
/// The database error.
pub(in crate::forms) async fn purge_form(
    conn: &mut PgConnection,
    form: &str,
) -> Result<u64, sqlx::Error> {
    let gone = sqlx::query(
        "delete from form_response where form_id = $1 and expires_at <= (now() at time zone 'utc')",
    )
    .bind(form)
    .execute(conn)
    .await?;
    Ok(gone.rows_affected())
}

/// Erases the answers to every form of one institution whose time is up.
///
/// # Errors
///
/// The database error.
pub(in crate::forms) async fn purge_workspace(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<u64, sqlx::Error> {
    let gone = sqlx::query(
        "delete from form_response
          where expires_at <= (now() at time zone 'utc')
            and form_id in (select id from form where workspace_id = $1)",
    )
    .bind(workspace)
    .execute(conn)
    .await?;
    Ok(gone.rows_affected())
}
