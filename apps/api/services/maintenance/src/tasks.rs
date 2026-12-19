//! The tasks: what each forgets and when it is due.

use std::{borrow::Cow, sync::Arc, time::Duration};

use domain_operations::retention::{
    OUTBOX_DEAD_KEEP_DAYS, OUTBOX_DELIVERED_KEEP_DAYS, SECRET_KEEP_DAYS, SECRET_KEYS, SECRET_TOPICS,
};
use integration::webhooks::{purge_batch, purgeable};
use jobs::schedule::{Context, Task, TaskFuture};
use sqlx::PgPool;

/// What one purge task does, as data. Every statement is built from these constants and nothing a
/// person typed.
struct Rule {
    name: &'static str,
    every: Duration,
    table: &'static str,
    /// A column that tells rows apart (`ctid` for a table whose key has several columns).
    key: &'static str,
    /// Which rows are due. May use `$2` when [`Rule::days`] is set.
    due: Cow<'static, str>,
    /// The oldest first.
    order: &'static str,
    /// The days bound to `$2`.
    days: Option<i32>,
    /// What to change instead of deleting.
    set: Option<Cow<'static, str>>,
}

impl Rule {
    /// The statement for one batch: a delete or an update of at most `$1` due rows, oldest first,
    /// skipping rows another statement holds; or, for a dry run, a count of at most `$1` of them.
    fn sql(&self, dry: bool) -> String {
        let (table, key, order, due) = (self.table, self.key, self.order, &self.due);
        if dry {
            return format!(
                "select count(*) from (select 1 from {table} where {due} limit $1) old"
            );
        }
        let verb = self.set.as_ref().map_or_else(
            || format!("delete from {table}"),
            |set| format!("update {table} set {set}"),
        );
        format!(
            "{verb} where {key} in (select {key} from {table} where {due} order by {order} limit $1 for update skip locked)"
        )
    }

    async fn step(&self, pool: &PgPool, limit: i64, dry: bool) -> Result<u64, sqlx::Error> {
        let sql = sqlx::AssertSqlSafe(self.sql(dry));
        if dry {
            let query = sqlx::query_scalar::<_, i64>(sql).bind(limit);
            let counted = match self.days {
                Some(days) => query.bind(days),
                None => query,
            }
            .fetch_one(pool)
            .await?;
            return Ok(u64::try_from(counted).unwrap_or(0));
        }
        let query = sqlx::query(sql).bind(limit);
        let done = match self.days {
            Some(days) => query.bind(days),
            None => query,
        }
        .execute(pool)
        .await?;
        Ok(done.rows_affected())
    }
}

/// A task that forgets the rows its [`Rule`] says are due.
struct Purge(Rule);

impl Task for Purge {
    fn name(&self) -> &'static str {
        self.0.name
    }

    fn every(&self) -> Duration {
        self.0.every
    }

    fn run<'a>(&'a self, ctx: &'a Context) -> TaskFuture<'a> {
        Box::pin(ctx.drain(|limit, dry| {
            let pool = ctx.pool.clone();
            let rule = &self.0;
            async move { rule.step(&pool, limit, dry).await }
        }))
    }
}

fn quoted(words: &[&str]) -> String {
    words
        .iter()
        .map(|word| format!("'{word}'"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Keys past their `expires_at`, which is set to 30 days after the key was used.
fn idempotency() -> Rule {
    Rule {
        name: "idempotency-keys",
        every: Duration::from_hours(1),
        table: "idempotency_key",
        key: "ctid",
        due: Cow::Borrowed("expires_at < now()"),
        order: "expires_at",
        days: None,
        set: None,
    }
}

/// Events delivered long enough ago that nobody will look into them.
fn outbox_delivered() -> Rule {
    Rule {
        name: "outbox-delivered",
        every: Duration::from_hours(1),
        table: "outbox_event",
        key: "id",
        due: Cow::Borrowed("delivered_at < now() - make_interval(days => $2)"),
        order: "delivered_at",
        days: Some(OUTBOX_DELIVERED_KEEP_DAYS),
        set: None,
    }
}

/// Events set aside for an operator who has had time to look at them.
fn outbox_dead() -> Rule {
    Rule {
        name: "outbox-dead",
        every: Duration::from_hours(6),
        table: "outbox_event",
        key: "id",
        due: Cow::Borrowed("dead_at < now() - make_interval(days => $2)"),
        order: "dead_at",
        days: Some(OUTBOX_DEAD_KEEP_DAYS),
        set: None,
    }
}

/// Removes a token from an event that still holds one after the token stopped opening anything.
/// The consumer removes it as soon as the mail is out; this catches the events that never got that
/// far (set aside, or stuck).
fn outbox_secrets() -> Rule {
    let removal = SECRET_KEYS
        .iter()
        .fold(String::from("payload"), |sql, key| {
            format!("{sql} - '{key}'")
        });
    Rule {
        name: "outbox-secrets",
        every: Duration::from_mins(30),
        table: "outbox_event",
        key: "id",
        due: Cow::Owned(format!(
            "topic in ({}) and created_at < now() - make_interval(days => $2) and payload ?| array[{}]",
            quoted(&SECRET_TOPICS),
            quoted(&SECRET_KEYS)
        )),
        order: "created_at",
        days: Some(SECRET_KEEP_DAYS),
        set: Some(Cow::Owned(format!("payload = {removal}"))),
    }
}

/// Answers whose time is up. The fact that a recipient answered stays on the recipient.
fn form_answers() -> Rule {
    Rule {
        name: "form-answers",
        every: Duration::from_hours(1),
        table: "form_response",
        key: "id",
        due: Cow::Borrowed("expires_at <= (now() at time zone 'utc')"),
        order: "expires_at",
        days: None,
        set: None,
    }
}

/// Forgets webhook deliveries past their keeping period.
struct Deliveries;

impl Task for Deliveries {
    fn name(&self) -> &'static str {
        "webhook-deliveries"
    }

    fn every(&self) -> Duration {
        Duration::from_hours(1)
    }

    fn run<'a>(&'a self, ctx: &'a Context) -> TaskFuture<'a> {
        Box::pin(ctx.drain(|limit, dry| {
            let pool = ctx.pool.clone();
            async move {
                if dry {
                    purgeable(&pool, limit).await
                } else {
                    purge_batch(&pool, limit).await
                }
            }
        }))
    }
}

/// Every task.
#[must_use]
pub fn all() -> Vec<Arc<dyn Task>> {
    vec![
        Arc::new(Purge(idempotency())),
        Arc::new(Purge(outbox_delivered())),
        Arc::new(Purge(outbox_dead())),
        Arc::new(Purge(outbox_secrets())),
        Arc::new(Deliveries),
        Arc::new(Purge(form_answers())),
    ]
}
