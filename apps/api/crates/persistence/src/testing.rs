//! A PostgreSQL that exists only for one test run.
//!
//! It starts a private cluster in a temporary directory on a free loopback port, trusts local
//! connections (so it holds no credential anyone could reuse), applies every migration once into a
//! template database, and hands out copies of it. Dropping the value stops the server and removes
//! the directory. It never reads the environment's `DATABASE_URL` and never connects to anything
//! it did not start.
//!
//! The PostgreSQL binaries come from `PATH`, or from the directory in `SLATEPENCIL_PG_BIN` (for
//! example `/opt/homebrew/opt/postgresql@18/bin`).

use std::{
    net::TcpListener,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicU32, Ordering},
};

use sqlx::{PgPool, postgres::PgPoolOptions};

/// The superuser of the throwaway cluster; it owns every table.
pub const OWNER: &str = "slatepencil";
/// The role the API connects as in tests: not a superuser, not the table owner, and not allowed to
/// bypass row-level security.
pub const APP_ROLE: &str = "slatepencil_app";

static NEXT_DATABASE: AtomicU32 = AtomicU32::new(0);

/// A running throwaway cluster.
#[derive(Debug)]
pub struct TempPostgres {
    dir: tempfile::TempDir,
    port: u16,
    bin: Option<PathBuf>,
}

fn tool(bin: Option<&Path>, name: &str) -> Command {
    Command::new(bin.map_or_else(|| PathBuf::from(name), |dir| dir.join(name)))
}

fn run(cmd: &mut Command, what: &str) -> Result<(), String> {
    let out = cmd
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("{what}: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{what} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ))
    }
}

impl TempPostgres {
    /// Starts the cluster and prepares the migrated template database.
    ///
    /// # Errors
    ///
    /// A message when the PostgreSQL binaries are missing or the server does not start.
    pub async fn start() -> Result<Self, String> {
        let bin = std::env::var_os("SLATEPENCIL_PG_BIN").map(PathBuf::from);
        let dir = tempfile::Builder::new()
            .prefix("slatepencil-rust-pg-")
            .tempdir()
            .map_err(|e| e.to_string())?;
        let port = TcpListener::bind("127.0.0.1:0")
            .and_then(|l| l.local_addr())
            .map_err(|e| e.to_string())?
            .port();
        let data = dir.path().join("data");
        run(
            tool(bin.as_deref(), "initdb")
                .args(["-D"])
                .arg(&data)
                .args(["-U", OWNER, "--auth=trust", "-E", "UTF8"]),
            "initdb",
        )?;
        run(
            tool(bin.as_deref(), "pg_ctl")
                .arg("-D")
                .arg(&data)
                .arg("-o")
                .arg(format!(
                    "-p {port} -k {} -c listen_addresses=127.0.0.1 -c fsync=off -c synchronous_commit=off",
                    dir.path().display()
                ))
                .arg("-l")
                .arg(dir.path().join("postgres.log"))
                .args(["-w", "start"]),
            "pg_ctl start",
        )?;
        let server = Self { dir, port, bin };
        server.prepare_template().await?;
        Ok(server)
    }

    /// The connection URL of database `name`, as the owner.
    #[must_use]
    pub fn url(&self, name: &str) -> String {
        format!(
            "postgres://{OWNER}@127.0.0.1:{}/{name}?sslmode=disable",
            self.port
        )
    }

    /// The connection URL of database `name`, as the unprivileged application role.
    #[must_use]
    pub fn app_url(&self, name: &str) -> String {
        format!(
            "postgres://{APP_ROLE}@127.0.0.1:{}/{name}?sslmode=disable",
            self.port
        )
    }

    async fn admin(&self) -> Result<PgPool, String> {
        PgPoolOptions::new()
            .max_connections(2)
            .connect(&self.url("postgres"))
            .await
            .map_err(|e| e.to_string())
    }

    async fn prepare_template(&self) -> Result<(), String> {
        let admin = self.admin().await?;
        sqlx::query("create database slatepencil_template")
            .execute(&admin)
            .await
            .map_err(|e| e.to_string())?;
        let template = PgPoolOptions::new()
            .max_connections(2)
            .connect(&self.url("slatepencil_template"))
            .await
            .map_err(|e| e.to_string())?;
        crate::migrate(&template).await.map_err(|e| e.to_string())?;
        let rls = include_str!("../rls/enable.sql");
        sqlx::raw_sql(rls)
            .execute(&template)
            .await
            .map_err(|e| format!("rls/enable.sql: {e}"))?;
        template.close().await;
        let role = format!(
            "do $$ begin
               if not exists (select from pg_roles where rolname = '{APP_ROLE}') then
                 create role {APP_ROLE} login nosuperuser nobypassrls nocreatedb nocreaterole;
               end if;
             end $$"
        );
        sqlx::raw_sql(sqlx::AssertSqlSafe(role))
            .execute(&admin)
            .await
            .map_err(|e| e.to_string())?;
        admin.close().await;
        Ok(())
    }

    /// A new database that is a copy of the migrated template, with the application role granted
    /// the rights the API needs. Returns its name.
    ///
    /// # Errors
    ///
    /// A message with the database error.
    pub async fn fresh_database(&self) -> Result<String, String> {
        let name = format!(
            "t{}_{}",
            std::process::id(),
            NEXT_DATABASE.fetch_add(1, Ordering::Relaxed)
        );
        let admin = self.admin().await?;
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "create database {name} template slatepencil_template"
        )))
        .execute(&admin)
        .await
        .map_err(|e| e.to_string())?;
        admin.close().await;
        let own = PgPoolOptions::new()
            .max_connections(1)
            .connect(&self.url(&name))
            .await
            .map_err(|e| e.to_string())?;
        let grants = format!(
            "grant usage on schema public to {APP_ROLE};
             grant select, insert, update, delete on all tables in schema public to {APP_ROLE};
             grant usage, select on all sequences in schema public to {APP_ROLE};"
        );
        sqlx::raw_sql(sqlx::AssertSqlSafe(grants))
            .execute(&own)
            .await
            .map_err(|e| e.to_string())?;
        own.close().await;
        Ok(name)
    }

    /// A pool on database `name` as the owner (fixtures, assertions that must see everything).
    ///
    /// # Errors
    ///
    /// A message with the database error.
    pub async fn owner_pool(&self, name: &str) -> Result<PgPool, String> {
        PgPoolOptions::new()
            .max_connections(4)
            .connect(&self.url(name))
            .await
            .map_err(|e| e.to_string())
    }
}

impl Drop for TempPostgres {
    fn drop(&mut self) {
        let _ = tool(self.bin.as_deref(), "pg_ctl")
            .arg("-D")
            .arg(self.dir.path().join("data"))
            .args(["stop", "-m", "immediate", "-w"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}
