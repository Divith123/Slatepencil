//! What day and time it is at the institution, read from one moment so the two never disagree
//! across midnight.

use domain_core::calendar::Moment;
use sqlx::PgConnection;

/// `YYYY-MM-DD"T"HH24:MI:SS.MS"Z"`, how the legacy printed a timestamp (`toISOString`).
pub(super) const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#;

/// Stored as UTC wall-clock text, the moment of writing, as the legacy wrote `new Date()`.
pub(super) const STAMP: &str = "clock_timestamp() at time zone 'utc'";

/// Where the institution is and what time it is there.
pub(super) struct Here {
    /// The time zone its days are kept in; UTC when it has not said or the name is unknown.
    pub(super) zone: String,
    /// Its day and time now.
    pub(super) now: Moment,
}

/// The institution's zone and the moment in it.
pub(super) async fn here(conn: &mut PgConnection, workspace: &str) -> Result<Here, sqlx::Error> {
    let zone: String = sqlx::query_scalar(
        "select case when exists (select 1 from pg_timezone_names where name = w.timezone)
                     then w.timezone else 'UTC' end
           from workspace w where w.id = $1",
    )
    .bind(workspace)
    .fetch_one(&mut *conn)
    .await?;
    let (day, time): (String, String) = sqlx::query_as(
        "select to_char(t, 'YYYY-MM-DD'), to_char(t, 'HH24:MI')
           from (select clock_timestamp() at time zone $1 as t) x",
    )
    .bind(&zone)
    .fetch_one(conn)
    .await?;
    Ok(Here {
        zone,
        now: Moment { day, time },
    })
}
