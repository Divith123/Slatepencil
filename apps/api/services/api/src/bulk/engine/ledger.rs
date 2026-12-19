//! The log of spreadsheet imports. An import that adds records is written inside one transaction
//! that first takes a lock on the kind of import in the institution, so the same file sent twice at
//! once (a double click, a retry after a timeout) is caught: the second finds the first in the log
//! and is refused, unless the person was told and sends it again with `repeat`.

use domain_operations::bulk::ImportedBefore;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::extract::access::Access;

/// The latest import of this exact file, if there was one, with its day and time in the
/// institution's own zone.
///
/// # Errors
///
/// The database error.
pub(in crate::bulk) async fn latest(
    conn: &mut PgConnection,
    workspace: &str,
    kind: &str,
    checksum: &str,
) -> Result<Option<ImportedBefore>, sqlx::Error> {
    let row: Option<(i32, String, String, String)> = sqlx::query_as(
        "with zone as (
             select case when exists (select 1 from pg_timezone_names where name = w.timezone)
                         then w.timezone else 'UTC' end as name
               from workspace w where w.id = $1
         )
         select d.created, d.actor_name,
                to_char((d.created_at at time zone 'UTC') at time zone zone.name, 'YYYY-MM-DD'),
                to_char((d.created_at at time zone 'UTC') at time zone zone.name, 'HH24:MI')
           from data_import d, zone
          where d.workspace_id = $1 and d.kind = $2 and d.checksum = $3
          order by d.created_at desc, d.id desc
          limit 1",
    )
    .bind(workspace)
    .bind(kind)
    .bind(checksum)
    .fetch_optional(conn)
    .await?;
    Ok(row.map(|(created, by_name, on, time)| ImportedBefore {
        created: i64::from(created),
        by_name,
        on,
        time,
    }))
}

/// Serialises imports of one kind in one institution until the transaction ends.
///
/// # Errors
///
/// The database error.
pub(in crate::bulk) async fn lock(
    conn: &mut PgConnection,
    workspace: &str,
    kind: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("select pg_advisory_xact_lock(hashtext($1))")
        .bind(format!("import:{workspace}:{kind}"))
        .execute(conn)
        .await?;
    Ok(())
}

/// What the check of a file found, to be kept in the log with the records.
pub(in crate::bulk) struct Outcome<'a> {
    /// The kind of import.
    pub kind: &'a str,
    /// The file's fingerprint.
    pub checksum: &'a str,
    /// Rows in the file.
    pub row_count: usize,
    /// Records the import added.
    pub created: usize,
    /// Rows whose record was there already.
    pub already_there: usize,
    /// Rows left out for a problem.
    pub left_out: usize,
}

/// Keeps the entry beside the records it describes.
///
/// # Errors
///
/// The database error.
pub(in crate::bulk) async fn record(
    conn: &mut PgConnection,
    access: &Access,
    outcome: &Outcome<'_>,
) -> Result<(), sqlx::Error> {
    let count = |n: usize| i32::try_from(n).unwrap_or(i32::MAX);
    sqlx::query(
        "insert into data_import (id, workspace_id, kind, checksum, row_count, created, already_there, left_out, actor_id, actor_name, created_at)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, now() at time zone 'utc')",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&access.workspace_id)
    .bind(outcome.kind)
    .bind(outcome.checksum)
    .bind(count(outcome.row_count))
    .bind(count(outcome.created))
    .bind(count(outcome.already_there))
    .bind(count(outcome.left_out))
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(conn)
    .await?;
    Ok(())
}
