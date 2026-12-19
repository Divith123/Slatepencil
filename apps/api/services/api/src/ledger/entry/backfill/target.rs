//! Which database a run will touch, written without its password.

/// Names the database a connection URL points at as `host:port/database`, leaving out the user, the
/// password and the options, so the line that tells the operator where `--apply` is about to write
/// can be printed and pasted anywhere.
///
/// ```
/// use api::ledger::entry::backfill::database_of;
///
/// assert_eq!(
///     database_of("postgres://app:s3cret@db.internal:5432/school?sslmode=require"),
///     "db.internal:5432/school"
/// );
/// assert_eq!(database_of("postgresql://localhost/school"), "localhost/school");
/// assert_eq!(database_of("postgres:///school?host=/tmp"), "this machine's socket/school");
/// assert_eq!(database_of("not a url"), "the database DATABASE_URL names");
/// ```
#[must_use]
pub fn database_of(url: &str) -> String {
    let Some((_, rest)) = url.split_once("://") else {
        return "the database DATABASE_URL names".to_owned();
    };
    let before_options = rest.split(['?', '#']).next().unwrap_or_default();
    let tail = before_options
        .rsplit_once('@')
        .map_or(before_options, |(_, tail)| tail);
    if tail.starts_with('/') {
        format!("this machine's socket{tail}")
    } else {
        tail.to_owned()
    }
}
