//! What an operator watches: how deep the queue is, how old its oldest event is, and what the
//! worker has done. Served on a private address.

use std::{sync::Arc, time::Duration};

use jobs::{
    Stats,
    schedule::{Observer, Outcome},
};
use observability::metrics::Registry;
use sqlx::PgPool;
use tokio::sync::watch;

/// The worker's metrics.
pub struct Metrics {
    registry: Registry,
}

impl Default for Metrics {
    fn default() -> Self {
        Self::new()
    }
}

impl Metrics {
    /// An empty set.
    #[must_use]
    pub fn new() -> Self {
        let registry = Registry::new();
        registry.describe("outbox_events", "Outbox events by state.");
        registry.describe(
            "outbox_oldest_ready_age_seconds",
            "Age of the oldest event that is ready to run.",
        );
        registry.describe(
            "worker_events_total",
            "Outbox events the worker finished with, by outcome.",
        );
        registry.describe(
            "webhook_deliveries_attempted_total",
            "Delivery attempts made.",
        );
        registry.describe(
            "mail_total",
            "Messages handed to the mail provider, by outcome: sent, refused for good, or to be retried.",
        );
        registry.describe(
            "storage_objects_deleted_total",
            "Files taken out of the bucket for deleted records.",
        );
        registry.describe(
            "ledger_journals_posted_total",
            "Posted journals the worker was told about.",
        );
        registry.describe(
            "worker_task_runs_total",
            "Runs of the worker's periodic tasks, by task and outcome.",
        );
        Self { registry }
    }

    /// Counts one message by what became of it: `sent`, `refused` or `retry`.
    pub fn mail(&self, outcome: &str) {
        self.registry
            .count("mail_total", 1, &[("outcome", outcome)]);
    }

    /// Counts files taken out of the bucket.
    pub fn objects_deleted(&self, n: usize) {
        self.registry.count(
            "storage_objects_deleted_total",
            u64::try_from(n).unwrap_or(u64::MAX),
            &[],
        );
    }

    /// Counts one posted journal.
    pub fn journal_posted(&self) {
        self.registry.count("ledger_journals_posted_total", 1, &[]);
    }

    /// Counts delivery attempts.
    pub fn deliveries_attempted(&self, n: usize) {
        self.registry.count(
            "webhook_deliveries_attempted_total",
            u64::try_from(n).unwrap_or(u64::MAX),
            &[],
        );
    }

    /// Reads the queue and the worker's counters into gauges.
    ///
    /// # Errors
    ///
    /// The database error.
    pub async fn refresh(&self, pool: &PgPool, stats: &Stats) -> Result<(), sqlx::Error> {
        use std::sync::atomic::Ordering::Relaxed;
        let (ready, leased, dead, age): (i64, i64, i64, Option<f64>) = sqlx::query_as(
            "select count(*) filter (where delivered_at is null and dead_at is null and (lease_expires_at is null or lease_expires_at < now())),
                    count(*) filter (where delivered_at is null and dead_at is null and lease_expires_at >= now()),
                    count(*) filter (where dead_at is not null),
                    extract(epoch from (now() - min(available_at) filter (where delivered_at is null and dead_at is null and available_at <= now())))::float8
               from outbox_event",
        )
        .fetch_one(pool)
        .await?;
        #[allow(clippy::cast_precision_loss)]
        for (state, n) in [("ready", ready), ("leased", leased), ("dead", dead)] {
            self.registry
                .gauge("outbox_events", n as f64, &[("state", state)]);
        }
        self.registry
            .gauge("outbox_oldest_ready_age_seconds", age.unwrap_or(0.0), &[]);
        #[allow(clippy::cast_precision_loss)]
        for (outcome, n) in [
            ("done", &stats.done),
            ("retried", &stats.retried),
            ("dead", &stats.dead),
            ("lease_lost", &stats.lease_lost),
            ("panicked", &stats.panicked),
        ] {
            self.registry.gauge(
                "worker_events_total",
                n.load(Relaxed) as f64,
                &[("outcome", outcome)],
            );
        }
        Ok(())
    }

    /// The text exposition.
    #[must_use]
    pub fn render(&self) -> String {
        self.registry.render()
    }
}

impl Observer for Metrics {
    fn finished(&self, task: &'static str, outcome: &Outcome) {
        let outcome = match outcome {
            Outcome::Ran { .. } => "ran",
            Outcome::Skipped => "skipped",
            Outcome::Failed(_) => "failed",
        };
        self.registry.count(
            "worker_task_runs_total",
            1,
            &[("task", task), ("outcome", outcome)],
        );
    }
}

/// Refreshes the gauges every ten seconds until `shutdown`.
pub async fn keep_fresh(
    metrics: Arc<Metrics>,
    pool: PgPool,
    stats: Arc<Stats>,
    mut shutdown: watch::Receiver<bool>,
) {
    while !*shutdown.borrow() {
        if let Err(error) = metrics.refresh(&pool, &stats).await {
            tracing::warn!(%error, "could not read the queue for metrics");
        }
        tokio::select! {
            () = tokio::time::sleep(Duration::from_secs(10)) => {}
            _ = shutdown.changed() => {}
        }
    }
}
