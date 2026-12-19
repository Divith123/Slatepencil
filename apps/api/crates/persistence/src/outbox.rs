//! The transactional outbox.
//!
//! A business change and the announcement of it are written in one transaction ([`enqueue`]), so
//! the announcement exists exactly when the change does. Workers then [`claim`] rows with
//! `FOR UPDATE SKIP LOCKED`, do the work outside any transaction, and [`ack`] or [`fail`] them.
//!
//! Delivery is at least once. Every lease bumps `fence`; acknowledging with a stale fence changes
//! nothing, so a worker that was too slow and lost its lease cannot mark the row done after another
//! worker took it over. Handlers must be idempotent.

use serde::Serialize;
use serde_json::Value;
use sqlx::{FromRow, PgConnection, PgPool, types::Json};
use uuid::Uuid;

/// A message to announce.
#[derive(Debug, Clone, Copy)]
pub struct NewEvent<'a> {
    /// The workspace the change happened in.
    pub workspace_id: &'a str,
    /// What happened, as a dotted name: `payment.recorded`.
    pub topic: &'a str,
    /// The kind of thing it happened to.
    pub aggregate_type: &'a str,
    /// Which one.
    pub aggregate_id: &'a str,
    /// Thin facts: ids and little else. Receivers fetch the record under their own authority.
    pub payload: &'a Value,
}

/// Writes the announcement inside the caller's transaction.
///
/// # Errors
///
/// The database error; the caller's transaction should then roll back.
pub async fn enqueue(conn: &mut PgConnection, event: &NewEvent<'_>) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "insert into outbox_event (workspace_id, topic, aggregate_type, aggregate_id, payload)
         values ($1, $2, $3, $4, $5) returning id",
    )
    .bind(event.workspace_id)
    .bind(event.topic)
    .bind(event.aggregate_type)
    .bind(event.aggregate_id)
    .bind(Json(event.payload))
    .fetch_one(conn)
    .await
}

/// A row a worker holds a lease on.
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Leased {
    /// The row.
    pub id: Uuid,
    /// The workspace.
    pub workspace_id: String,
    /// What happened.
    pub topic: String,
    /// The kind of thing it happened to.
    pub aggregate_type: String,
    /// Which one.
    pub aggregate_id: String,
    /// The facts.
    #[sqlx(json)]
    pub payload: Value,
    /// How many times it has been leased, this time included.
    pub attempts: i32,
    /// The fence this lease holds; pass it back to [`ack`] or [`fail`].
    pub fence: i64,
    /// When the change that this row announces was committed.
    pub created_at: sqlx::types::time::OffsetDateTime,
}

/// How many rows to lease and for how long.
#[derive(Debug, Clone, Copy)]
pub struct ClaimPlan {
    /// The most rows to lease at once.
    pub batch: i64,
    /// The most of those that may belong to one workspace, so a workspace that floods the queue
    /// cannot keep the others waiting: each takes its turn, oldest first, within this share.
    pub per_workspace: i64,
    /// How long the lease lasts before another worker may take the row over.
    pub lease_seconds: f64,
}

impl ClaimPlan {
    /// A plan with no fairness cap: the oldest `batch` rows, whoever they belong to.
    #[must_use]
    pub const fn oldest(batch: i64, lease_seconds: f64) -> Self {
        Self {
            batch,
            per_workspace: batch,
            lease_seconds,
        }
    }
}

/// Leases ready rows, oldest first and at most `plan.per_workspace` from any one workspace.
///
/// # Errors
///
/// The database error.
pub async fn claim(
    pool: &PgPool,
    worker: &str,
    plan: ClaimPlan,
) -> Result<Vec<Leased>, sqlx::Error> {
    sqlx::query_as(
        "with picked as (
             -- The rows that are next in line, each workspace taking turns: a row's turn is its
             -- place in its own workspace's queue, so every workspace's first row comes before
             -- any workspace's second.
             select id from (
                 select id, available_at, created_at,
                        row_number() over (partition by workspace_id order by available_at, created_at) as turn
                   from outbox_event
                  where delivered_at is null and dead_at is null
                    and available_at <= now()
                    and (lease_expires_at is null or lease_expires_at < now())
             ) ranked
              where turn <= $4
              order by turn, available_at, created_at
              limit $2
         ), locked as (
             select e.id from outbox_event e
              where e.id in (select id from picked)
                -- Checked again on the locked row: after waiting for a lock the database re-checks the
                -- row it finally gets, and only these conditions are re-checked. Without them a row
                -- another worker leased a moment ago would be leased a second time.
                and e.delivered_at is null and e.dead_at is null
                and e.available_at <= now()
                and (e.lease_expires_at is null or e.lease_expires_at < now())
                for update skip locked
         )
         update outbox_event e
            set leased_by = $1,
                lease_expires_at = now() + make_interval(secs => $3),
                attempts = e.attempts + 1,
                fence = e.fence + 1
           from locked
          where e.id = locked.id
      returning e.id, e.workspace_id, e.topic, e.aggregate_type, e.aggregate_id,
                e.payload, e.attempts, e.fence, e.created_at",
    )
    .bind(worker)
    .bind(plan.batch)
    .bind(plan.lease_seconds)
    .bind(plan.per_workspace)
    .fetch_all(pool)
    .await
}

/// Extends a lease the worker still holds. `false` means the lease was lost: another worker took
/// the row over, or it finished, and the caller must stop work on it.
///
/// # Errors
///
/// The database error.
pub async fn renew(
    pool: &PgPool,
    id: Uuid,
    fence: i64,
    lease_seconds: f64,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(
        "update outbox_event set lease_expires_at = now() + make_interval(secs => $3)
          where id = $1 and fence = $2 and delivered_at is null and dead_at is null",
    )
    .bind(id)
    .bind(fence)
    .bind(lease_seconds)
    .execute(pool)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// Gives a lease back unused (the worker is shutting down): the row is ready at once, and the
/// attempt that never ran does not count against it.
///
/// # Errors
///
/// The database error.
pub async fn release(pool: &PgPool, id: Uuid, fence: i64) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(
        "update outbox_event
            set leased_by = null, lease_expires_at = null, attempts = greatest(attempts - 1, 0)
          where id = $1 and fence = $2 and delivered_at is null and dead_at is null",
    )
    .bind(id)
    .bind(fence)
    .execute(pool)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// Sets a row aside for an operator at once: it can never succeed (no handler, a malformed
/// payload), so trying again would only delay saying so.
///
/// # Errors
///
/// The database error.
pub async fn bury(pool: &PgPool, id: Uuid, fence: i64, error: &str) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(
        "update outbox_event
            set dead_at = now(), leased_by = null, lease_expires_at = null, last_error = left($3, 2000)
          where id = $1 and fence = $2 and delivered_at is null and dead_at is null",
    )
    .bind(id)
    .bind(fence)
    .bind(error)
    .execute(pool)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// Marks a leased row done. Returns `false` when the lease was lost (the fence moved on) or the row
/// was already finished; the caller must then treat its work as possibly duplicated.
///
/// # Errors
///
/// The database error.
pub async fn ack(pool: &PgPool, id: Uuid, fence: i64) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(
        "update outbox_event
            set delivered_at = now(), leased_by = null, lease_expires_at = null, last_error = null
          where id = $1 and fence = $2 and delivered_at is null and dead_at is null",
    )
    .bind(id)
    .bind(fence)
    .execute(pool)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// What [`fail`] did with a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failed {
    /// It will be tried again after a delay.
    Retry,
    /// It ran out of attempts and was set aside for an operator.
    Dead,
    /// The lease was already lost; nothing changed.
    LeaseLost,
}

/// Records a failed attempt. The row is retried after an exponential, jittered delay
/// (`base_seconds * 2^(attempts-1)`, capped at `cap_seconds`) until `max_attempts`, then set aside.
///
/// # Errors
///
/// The database error.
pub async fn fail(
    pool: &PgPool,
    id: Uuid,
    fence: i64,
    error: &str,
    max_attempts: i32,
    base_seconds: f64,
    cap_seconds: f64,
) -> Result<Failed, sqlx::Error> {
    let state: Option<bool> = sqlx::query_scalar(
        "update outbox_event
            set last_error = left($3, 2000),
                leased_by = null,
                lease_expires_at = null,
                dead_at = case when attempts >= $4 then now() else null end,
                available_at = case when attempts >= $4 then available_at else
                    now() + make_interval(secs =>
                        least($6::float8, $5::float8 * power(2, attempts - 1)) * (0.5 + random() / 2)) end
          where id = $1 and fence = $2 and delivered_at is null and dead_at is null
          returning dead_at is not null",
    )
    .bind(id)
    .bind(fence)
    .bind(error)
    .bind(max_attempts)
    .bind(base_seconds)
    .bind(cap_seconds)
    .fetch_optional(pool)
    .await?;
    Ok(match state {
        None => Failed::LeaseLost,
        Some(true) => Failed::Dead,
        Some(false) => Failed::Retry,
    })
}
