//! Sending the deliveries that are due, and recording how each went.
//!
//! Several workers may run this at once: each takes the rows it sends with a lock that skips rows
//! already taken and pushes their next attempt a lease into the future, so a delivery is attempted
//! by one worker at a time and is attempted again if that worker dies. Delivery is therefore at
//! least once; every attempt carries the event's id, which is how a receiver ignores a repeat. An
//! endpoint whose attempts keep failing, or that answers 410, is paused and an announcement is
//! written for its owner.

use std::sync::Arc;

use domain_operations::webhooks::{
    retry::{DELIVERY_KEEP_DAYS, PAUSE_AFTER_FAILURES, retry_delay_minutes},
    secret_box::open,
    signing::signature_header,
};
use persistence::outbox::{self, NewEvent};
use serde_json::{Value, json};
use sqlx::{FromRow, PgPool, types::Json};
use tokio::{sync::Semaphore, task::JoinSet};

use super::sender::Sender;

/// The outbox topic written when an endpoint is paused, for whoever tells its owner.
pub const PAUSED_TOPIC: &str = "webhook.paused";

/// How long a delivery is held by the worker that took it, in case that worker dies mid-send.
const LEASE_SECONDS: f64 = 120.0;
const PARALLEL: usize = 5;

#[derive(Debug, FromRow)]
struct Due {
    id: String,
    workspace_id: String,
    webhook_id: String,
    event_id: String,
    payload: Json<Value>,
    attempts: i32,
}

#[derive(Debug, FromRow)]
struct Endpoint {
    name: String,
    url: String,
    secret: String,
    previous_secret: Option<String>,
    previous_valid: bool,
}

/// What an attempt came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outcome {
    /// The receiver answered 2xx.
    pub delivered: bool,
    /// The receiver answered that it is gone (410).
    pub gone: bool,
}

async fn claim(pool: &PgPool, batch: i64) -> Result<Vec<Due>, sqlx::Error> {
    sqlx::query_as(
        "with due as (
             select d.id from integration_delivery d
               join integration_webhook w on w.id = d.webhook_id
              where d.status = 'pending' and d.next_attempt_at <= now() at time zone 'utc' and w.status = 'active'
              order by d.next_attempt_at
              limit $1
                for update of d skip locked
         )
         update integration_delivery d
            set next_attempt_at = (now() at time zone 'utc') + make_interval(secs => $2)
           from due where d.id = due.id
       returning d.id, d.workspace_id, d.webhook_id, d.event_id, d.payload, d.attempts",
    )
    .bind(batch)
    .bind(LEASE_SECONDS)
    .fetch_all(pool)
    .await
}

/// Sends what is due and returns how many attempts were made.
///
/// # Errors
///
/// The database error from taking the rows. A failure to send is recorded on the delivery, not
/// returned.
pub async fn run_due(
    pool: &PgPool,
    sender: &Sender,
    server_secret: &str,
    batch: i64,
) -> Result<usize, sqlx::Error> {
    let due = claim(pool, batch).await?;
    let count = due.len();
    let permits = Arc::new(Semaphore::new(PARALLEL));
    let mut tasks = JoinSet::new();
    for row in due {
        let (pool, sender, secret) = (pool.clone(), sender.clone(), server_secret.to_owned());
        let Ok(permit) = Arc::clone(&permits).acquire_owned().await else {
            break;
        };
        tasks.spawn(async move {
            if let Err(error) = attempt(&pool, &sender, &secret, &row).await {
                tracing::warn!(%error, delivery = %row.id, "could not record a delivery attempt");
            }
            drop(permit);
        });
    }
    while tasks.join_next().await.is_some() {}
    Ok(count)
}

/// A delivery ready to send: where, what, and the headers that sign it.
struct Prepared {
    name: String,
    url: String,
    body: String,
    headers: Vec<(&'static str, String)>,
}

/// Why a delivery was not sent.
enum Skipped {
    /// The endpoint no longer exists.
    NoEndpoint,
    /// The signing secret could not be opened.
    Unsignable,
}

async fn prepare(
    pool: &PgPool,
    server_secret: &str,
    row: &Due,
) -> Result<Result<Prepared, Skipped>, sqlx::Error> {
    let endpoint: Option<Endpoint> = sqlx::query_as(
        "select name, url, secret, previous_secret,
                coalesce(previous_secret_until > (now() at time zone 'utc'), false) as previous_valid
           from integration_webhook where id = $1",
    )
    .bind(&row.webhook_id)
    .fetch_optional(pool)
    .await?;
    let Some(endpoint) = endpoint else {
        return Ok(Err(Skipped::NoEndpoint));
    };

    let mut sealed: Vec<&str> = vec![&endpoint.secret];
    if let Some(previous) = endpoint
        .previous_secret
        .as_deref()
        .filter(|_| endpoint.previous_valid)
    {
        sealed.push(previous);
    }
    let mut secrets = Vec::new();
    for one in sealed {
        match open(one, server_secret) {
            Ok(plain) => secrets.push(plain),
            Err(_) => return Ok(Err(Skipped::Unsignable)),
        }
    }
    let body = row.payload.0.to_string();
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0));
    let refs: Vec<&str> = secrets.iter().map(String::as_str).collect();
    let headers = vec![
        ("content-type", "application/json".to_owned()),
        ("user-agent", "Slatepencil-Webhooks/1".to_owned()),
        ("webhook-id", row.event_id.clone()),
        ("webhook-timestamp", seconds.to_string()),
        (
            "webhook-signature",
            signature_header(&refs, &row.event_id, seconds, &body),
        ),
    ];
    Ok(Ok(Prepared {
        name: endpoint.name,
        url: endpoint.url,
        body,
        headers,
    }))
}

async fn attempt(
    pool: &PgPool,
    sender: &Sender,
    server_secret: &str,
    row: &Due,
) -> Result<(), sqlx::Error> {
    let ready = match prepare(pool, server_secret, row).await? {
        Ok(ready) => ready,
        Err(Skipped::NoEndpoint) => return Ok(()),
        Err(Skipped::Unsignable) => return record_unsignable(pool, row).await,
    };
    let (status, ms, error) = match sender.post(&ready.url, &ready.headers, ready.body).await {
        Ok(result) if (200..=299).contains(&result.status) => {
            (Some(result.status), result.ms, String::new())
        }
        Ok(result) => (
            Some(result.status),
            result.ms,
            format!("The receiver answered {}.", result.status),
        ),
        Err(failure) => (None, 0, failure.0),
    };
    let delivered = error.is_empty();
    let gone = status == Some(410);
    let attempts = u32::try_from(row.attempts + 1).unwrap_or(u32::MAX);
    let wait = if delivered || gone {
        None
    } else {
        retry_delay_minutes(attempts)
    };

    let entry = json!([{
        "at": time_now_iso(pool).await?,
        "status": status,
        "ms": ms,
        "error": error,
    }]);
    sqlx::query(
        "update integration_delivery
            set status = $2, attempts = attempts + 1, log = log || $3::jsonb, response_status = $4, error = $5,
                next_attempt_at = case when $6::int is null then null
                                       else (now() at time zone 'utc') + make_interval(mins => $6::int) end,
                delivered_at = case when $2 = 'delivered' then now() at time zone 'utc' end
          where id = $1",
    )
    .bind(&row.id)
    .bind(if delivered { "delivered" } else if wait.is_some() { "pending" } else { "failed" })
    .bind(entry)
    .bind(status.map(i32::from))
    .bind(&error)
    .bind(wait.map(|m| i32::try_from(m).unwrap_or(i32::MAX)))
    .execute(pool)
    .await?;

    settle(
        pool,
        &row.workspace_id,
        &row.webhook_id,
        &ready.name,
        Outcome { delivered, gone },
    )
    .await
}

async fn time_now_iso(pool: &PgPool) -> Result<String, sqlx::Error> {
    sqlx::query_scalar(
        r#"select to_char(now() at time zone 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"')"#,
    )
    .fetch_one(pool)
    .await
}

/// The secret could not be opened (sealed under another server secret, or damaged): nothing can be
/// signed, so there is nothing to retry. The delivery says so, and the endpoint's health is left
/// alone because the receiver did nothing wrong.
async fn record_unsignable(pool: &PgPool, row: &Due) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update integration_delivery set status = 'failed', error = 'The signing secret could not be read.', next_attempt_at = null
          where id = $1",
    )
    .bind(&row.id)
    .execute(pool)
    .await?;
    Ok(())
}

/// Counts a result toward the endpoint's health, and pauses it when it has failed too often. The
/// pause and the announcement to its owner are written together.
async fn settle(
    pool: &PgPool,
    workspace_id: &str,
    webhook_id: &str,
    name: &str,
    outcome: Outcome,
) -> Result<(), sqlx::Error> {
    if outcome.delivered {
        sqlx::query("update integration_webhook set consecutive_failures = 0 where id = $1 and consecutive_failures <> 0")
            .bind(webhook_id)
            .execute(pool)
            .await?;
        return Ok(());
    }
    let mut tx = pool.begin().await?;
    let failures: Option<i32> = sqlx::query_scalar(
        "update integration_webhook set consecutive_failures = consecutive_failures + 1 where id = $1 returning consecutive_failures",
    )
    .bind(webhook_id)
    .fetch_optional(&mut *tx)
    .await?;
    if !outcome.gone && failures.unwrap_or(0) < PAUSE_AFTER_FAILURES {
        return tx.commit().await;
    }
    let reason = if outcome.gone {
        "The receiver answered that it is gone (410).".to_owned()
    } else {
        format!("The last {PAUSE_AFTER_FAILURES} attempts all failed.")
    };
    let paused: Option<String> = sqlx::query_scalar(
        "update integration_webhook set status = 'attention', paused_reason = $2, updated_at = now() at time zone 'utc'
          where id = $1 and status = 'active' returning id",
    )
    .bind(webhook_id)
    .bind(&reason)
    .fetch_optional(&mut *tx)
    .await?;
    if paused.is_some() {
        outbox::enqueue(
            &mut tx,
            &NewEvent {
                workspace_id,
                topic: PAUSED_TOPIC,
                aggregate_type: "integration_webhook",
                aggregate_id: webhook_id,
                payload: &json!({"webhookId": webhook_id, "name": name, "reason": reason}),
            },
        )
        .await?;
    }
    tx.commit().await
}

/// Forgets deliveries older than the keeping period. The audit of changes is kept.
///
/// # Errors
///
/// The database error.
pub async fn purge(pool: &PgPool) -> Result<u64, sqlx::Error> {
    let gone = sqlx::query("delete from integration_delivery where created_at < (now() at time zone 'utc') - make_interval(days => $1::int)")
        .bind(i32::try_from(DELIVERY_KEEP_DAYS).unwrap_or(30))
        .execute(pool)
        .await?;
    Ok(gone.rows_affected())
}
