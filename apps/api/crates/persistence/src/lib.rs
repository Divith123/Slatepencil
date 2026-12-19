//! PostgreSQL access for the Slatepencil API and workers.
//!
//! - [`MIGRATOR`]: the versioned SQL in `migrations/`. `0001` is the schema the legacy Drizzle
//!   migrations produce; everything after it is a new, reviewed file.
//! - [`tenant`]: transactions that carry the caller's workspace to the database, so row-level
//!   security can back up the application's own checks.
//! - [`outbox`]: the transactional outbox and its leased, fenced consumers.
//! - [`ledger`]: immutable, balanced double entry, posted inside the caller's transaction.
//! - `testing` (feature `testing`): a throwaway PostgreSQL for tests.
//!
//! Queries are explicit SQL. Every query that touches tenant data is parameterised by the
//! workspace taken from the verified session, never from the request.

#![forbid(unsafe_code)]

pub mod ledger;
pub mod outbox;
pub mod tenant;
#[cfg(feature = "testing")]
pub mod testing;

use std::time::Duration;

use sqlx::{PgPool, migrate::Migrator, postgres::PgPoolOptions};

/// The migrations, embedded at compile time.
pub static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

/// Why a database operation failed.
#[derive(Debug, thiserror::Error)]
pub enum PersistenceError {
    /// The database refused or failed the statement.
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
    /// A migration could not be applied.
    #[error("migration failed: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),
}

/// Opens a pool with a hard ceiling on connections and a short acquire timeout, so a slow database
/// shows up as a fast, bounded failure instead of a growing queue of requests.
///
/// # Errors
///
/// [`PersistenceError::Database`] when the first connection cannot be made.
pub async fn connect(url: &str, max_connections: u32) -> Result<PgPool, PersistenceError> {
    Ok(PgPoolOptions::new()
        .max_connections(max_connections)
        .acquire_timeout(Duration::from_secs(5))
        .connect(url)
        .await?)
}

/// Applies every pending migration.
///
/// # Errors
///
/// [`PersistenceError::Migration`] naming the migration that failed.
pub async fn migrate(pool: &PgPool) -> Result<(), PersistenceError> {
    MIGRATOR.run(pool).await?;
    Ok(())
}

/// `true` when the database answers a trivial query. Used by the readiness probe.
pub async fn ping(pool: &PgPool) -> bool {
    sqlx::query_scalar::<_, i32>("select 1")
        .fetch_one(pool)
        .await
        .is_ok()
}
