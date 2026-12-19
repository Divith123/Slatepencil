//! Forgetting old deliveries a few at a time, so that a long backlog never holds a lock or a
//! connection for long. [`super::purge`] forgets them all in one statement.

use domain_operations::webhooks::retry::DELIVERY_KEEP_DAYS;
use sqlx::PgPool;

const OLD: &str = "created_at < (now() at time zone 'utc') - make_interval(days => $1::int)";

fn keep_days() -> i32 {
    i32::try_from(DELIVERY_KEEP_DAYS).unwrap_or(30)
}

/// Forgets up to `limit` deliveries older than the keeping period, oldest first, and returns how
/// many went. Rows another statement holds are left for the next call. The audit of changes is kept.
///
/// # Errors
///
/// The database error.
pub async fn purge_batch(pool: &PgPool, limit: i64) -> Result<u64, sqlx::Error> {
    let gone = sqlx::query(sqlx::AssertSqlSafe(format!(
        "delete from integration_delivery where id in (
             select id from integration_delivery where {OLD} order by created_at limit $2 for update skip locked)"
    )))
    .bind(keep_days())
    .bind(limit)
    .execute(pool)
    .await?;
    Ok(gone.rows_affected())
}

/// How many deliveries are past their keeping period, counting at most `cap`. What a dry run says.
///
/// # Errors
///
/// The database error.
pub async fn purgeable(pool: &PgPool, cap: i64) -> Result<u64, sqlx::Error> {
    let n: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from (select 1 from integration_delivery where {OLD} limit $2) old"
    )))
    .bind(keep_days())
    .bind(cap)
    .fetch_one(pool)
    .await?;
    Ok(u64::try_from(n).unwrap_or(0))
}
