//! Applies the pending database migrations. The row-level security statements (`rls/enable.sql`
//! and `rls/parts/`) are a separate operator step and are not applied here.
//!
//! ```text
//! DATABASE_URL=postgres://owner@... migrate            # apply what is pending
//! DATABASE_URL=postgres://owner@... migrate --status   # say what is applied and pending, change nothing
//! ```
//!
//! Run it as the role that owns the tables, never as the API's role: the API may not change the
//! schema. It can be run again at any time; a migration that was applied is left alone, and one
//! whose file changed since it was applied is refused by `SQLx`.

#![forbid(unsafe_code)]

use std::process::ExitCode;

use persistence::MIGRATOR;

#[tokio::main]
async fn main() -> ExitCode {
    let status_only = std::env::args().skip(1).any(|arg| arg == "--status");
    let Ok(url) = std::env::var("DATABASE_URL") else {
        eprintln!("DATABASE_URL is not set");
        return ExitCode::from(2);
    };
    let pool = match persistence::connect(&url, 2).await {
        Ok(pool) => pool,
        Err(error) => {
            eprintln!("cannot reach the database: {error}");
            return ExitCode::FAILURE;
        }
    };
    let applied: Vec<i64> = sqlx::query_scalar("select version from _sqlx_migrations order by 1")
        .fetch_all(&pool)
        .await
        .unwrap_or_default();
    for migration in MIGRATOR.migrations.iter() {
        let state = if applied.contains(&migration.version) {
            "applied"
        } else {
            "pending"
        };
        println!(
            "{:>4} {state:<8} {}",
            migration.version, migration.description
        );
    }
    if status_only {
        return ExitCode::SUCCESS;
    }
    match persistence::migrate(&pool).await {
        Ok(()) => {
            println!("migrations are up to date");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("migration failed: {error}");
            ExitCode::FAILURE
        }
    }
}
