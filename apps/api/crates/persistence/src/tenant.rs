//! Transactions that carry the caller's workspace to the database.
//!
//! Every statement a request runs happens inside a [`TenantTx`]. It sets `app.workspace_id` with
//! `set_config(..., is_local => true)`, so the value lives and dies with the transaction: a pooled
//! connection can never hand the previous caller's workspace to the next one. The row-level
//! security policies in `rls/enable.sql` read it. They are a second defence: handlers still filter
//! by the workspace themselves.

use sqlx::{PgPool, Postgres, Transaction};

/// A transaction bound to one workspace.
#[derive(Debug)]
pub struct TenantTx {
    tx: Transaction<'static, Postgres>,
}

impl TenantTx {
    /// Starts a transaction and binds it to `workspace_id`.
    ///
    /// # Errors
    ///
    /// The database error if the transaction cannot start.
    pub async fn begin(pool: &PgPool, workspace_id: &str) -> Result<Self, sqlx::Error> {
        let mut tx = pool.begin().await?;
        sqlx::query("select set_config('app.workspace_id', $1, true)")
            .bind(workspace_id)
            .execute(&mut *tx)
            .await?;
        Ok(Self { tx })
    }

    /// The connection to run statements on.
    pub fn conn(&mut self) -> &mut sqlx::PgConnection {
        &mut self.tx
    }

    /// Commits. Dropping the value without calling this rolls back, including when the request is
    /// cancelled.
    ///
    /// # Errors
    ///
    /// The database error if the commit fails; nothing was written.
    pub async fn commit(self) -> Result<(), sqlx::Error> {
        self.tx.commit().await
    }
}
