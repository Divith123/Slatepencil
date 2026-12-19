//! The two steps every ledger write begins with: check whose transaction this is, then take the
//! workspace's ledger lock.

use sqlx::PgConnection;

use super::PostError;

/// Refuses to continue unless the transaction is bound to `workspace` ([`TenantTx`] does that).
/// Every function of the ledger begins with it, reads included.
///
/// A journal carries its workspace so the caller states what it believes; the transaction carries
/// the workspace the session proved. They must agree. The row-level security policy says the same
/// thing from inside the database, but it is only a second defence and may not be switched on.
///
/// [`TenantTx`]: crate::tenant::TenantTx
pub(super) async fn require_bound_to(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<(), PostError> {
    let bound: Option<String> =
        sqlx::query_scalar("select current_setting('app.workspace_id', true)")
            .fetch_one(&mut *conn)
            .await?;
    if bound.as_deref() == Some(workspace) {
        Ok(())
    } else {
        Err(PostError::WrongWorkspace)
    }
}

/// Takes the workspace's ledger lock for the rest of the caller's transaction, before the caller
/// reads what is already posted.
///
/// [`post`](super::post()) takes this lock itself, but it can only protect what it reads after
/// taking it. A caller that first reads the books to decide *what* to post (a charge that was edited,
/// an award taken back: the difference between the books and the document) would read them
/// before the lock and so could act on entries another request is about to commit. Take the lock
/// first and read afterwards: the read then sees every entry committed before it. Take it after the
/// request's own rows are locked and written, so the ledger lock is always the last lock held and
/// no two requests wait on each other.
///
/// ```no_run
/// use persistence::{ledger, tenant::TenantTx};
///
/// async fn follow_the_document(pool: &sqlx::PgPool, workspace: &str) -> Result<(), Box<dyn std::error::Error>> {
///     let mut tx = TenantTx::begin(pool, workspace).await?;
///     // ... the document's own rows ...
///     ledger::lock_for_posting(tx.conn(), workspace).await?;
///     // read what the books hold for the document, then post only the difference
///     tx.commit().await?;
///     Ok(())
/// }
/// # let _ = follow_the_document;
/// ```
///
/// # Errors
///
/// [`PostError::WrongWorkspace`] when the transaction is bound to another workspace,
/// [`PostError::Database`].
pub async fn lock_for_posting(conn: &mut PgConnection, workspace: &str) -> Result<(), PostError> {
    require_bound_to(conn, workspace).await?;
    lock_workspace(conn, workspace).await?;
    Ok(())
}

/// Takes the workspace's ledger lock, creating its counter on first use. The lock lasts until the
/// caller's transaction ends. Everything that decides on what is already posted (has this key been
/// used, has this event been seen) reads after this statement, in its own statement.
pub(super) async fn lock_workspace(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("insert into ledger_sequence (workspace_id) values ($1) on conflict do nothing")
        .bind(workspace)
        .execute(&mut *conn)
        .await?;
    sqlx::query("select last_seq from ledger_sequence where workspace_id = $1 for update")
        .bind(workspace)
        .fetch_one(&mut *conn)
        .await?;
    Ok(())
}

/// The next posting number. Call it only while holding [`lock_workspace`]'s lock.
pub(super) async fn next_seq(conn: &mut PgConnection, workspace: &str) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "update ledger_sequence set last_seq = last_seq + 1 where workspace_id = $1 returning last_seq",
    )
    .bind(workspace)
    .fetch_one(conn)
    .await
}
