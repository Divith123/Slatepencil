//! Dating a moment in an institution's own time zone.

/// A `with` clause naming the institution's zone (`$1` is the workspace), UTC when the zone is not
/// one the database knows, as the legacy fell back when `Intl` refused a name.
pub(crate) const ZONE: &str = "zone as (
    select case when exists (select 1 from pg_timezone_names where name = w.timezone)
                then w.timezone else 'UTC' end as name
      from workspace w where w.id = $1
)";

/// `YYYY-MM-DD` of the `timestamp` column `column` (kept as UTC) in the zone named by [`ZONE`].
pub(crate) fn local(column: &str, shape: &str) -> String {
    format!("to_char(({column} at time zone 'UTC') at time zone zone.name, '{shape}')")
}

/// The date shape.
pub(crate) const LOCAL_DATE: &str = "YYYY-MM-DD";
/// The time-of-day shape, 24 hours.
pub(crate) const LOCAL_TIME: &str = "HH24:MI";
