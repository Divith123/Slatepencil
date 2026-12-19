//! What day it is at an institution.

use sqlx::PgConnection;

/// Today's date at the institution, in its own time zone (UTC if the zone is unknown), `YYYY-MM-DD`.
///
/// A night belongs to the day it begins on, so everything that asks "today" at one moment agrees.
///
/// # Errors
///
/// The database error.
pub async fn today(conn: &mut PgConnection, workspace_id: &str) -> Result<String, sqlx::Error> {
    sqlx::query_scalar(
        "select (now() at time zone case when exists (select 1 from pg_timezone_names where name = timezone)
                                         then timezone else 'UTC' end)::date::text
           from workspace where id = $1",
    )
    .bind(workspace_id)
    .fetch_one(conn)
    .await
}
