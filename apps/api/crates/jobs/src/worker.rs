//! The claim, run, acknowledge loop.

use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

use persistence::outbox::{self, ClaimPlan, Failed, Leased};
use sqlx::PgPool;
use tokio::{
    sync::{Semaphore, watch},
    task::JoinSet,
    time::{MissedTickBehavior, interval},
};
use uuid::Uuid;

use crate::handler::{Handler, JobError};

/// How a worker behaves.
#[derive(Debug, Clone)]
pub struct Settings {
    /// Names this worker in the lease, for operators.
    pub worker_id: String,
    /// The most rows leased in one go.
    pub batch: i64,
    /// The most of a batch that one workspace may take.
    pub per_workspace: i64,
    /// Handlers running at once.
    pub concurrency: usize,
    /// How long a lease lasts without a heartbeat.
    pub lease: Duration,
    /// How long to sleep when the queue is empty.
    pub idle_poll: Duration,
    /// Attempts before a row is set aside.
    pub max_attempts: i32,
    /// The first retry delay; each later one doubles, with jitter.
    pub backoff_base: Duration,
    /// The longest retry delay.
    pub backoff_cap: Duration,
    /// How long in-flight handlers get after the shutdown signal.
    pub grace: Duration,
}

impl Settings {
    /// Sensible defaults for a production worker.
    #[must_use]
    pub fn new(worker_id: impl Into<String>) -> Self {
        Self {
            worker_id: worker_id.into(),
            batch: 50,
            per_workspace: 10,
            concurrency: 16,
            lease: Duration::from_secs(60),
            idle_poll: Duration::from_secs(2),
            max_attempts: 8,
            backoff_base: Duration::from_secs(5),
            backoff_cap: Duration::from_mins(15),
            grace: Duration::from_secs(20),
        }
    }
}

/// Counters an operator can read.
#[derive(Debug, Default)]
pub struct Stats {
    /// Rows leased.
    pub claimed: AtomicU64,
    /// Rows acknowledged.
    pub done: AtomicU64,
    /// Failed attempts that will be retried.
    pub retried: AtomicU64,
    /// Rows set aside.
    pub dead: AtomicU64,
    /// Leases lost while a handler was running.
    pub lease_lost: AtomicU64,
    /// Handlers that panicked.
    pub panicked: AtomicU64,
}

/// A worker for the outbox.
pub struct Worker {
    pool: PgPool,
    handlers: Vec<Arc<dyn Handler>>,
    settings: Settings,
    stats: Arc<Stats>,
    in_flight: Arc<Mutex<HashMap<Uuid, i64>>>,
}

impl Worker {
    /// A worker that runs `handlers` against the rows in `pool`.
    #[must_use]
    pub fn new(pool: PgPool, handlers: Vec<Arc<dyn Handler>>, settings: Settings) -> Self {
        Self {
            pool,
            handlers,
            settings,
            stats: Arc::new(Stats::default()),
            in_flight: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// The counters.
    #[must_use]
    pub fn stats(&self) -> Arc<Stats> {
        Arc::clone(&self.stats)
    }

    fn plan(&self, room: usize) -> ClaimPlan {
        let batch = i64::try_from(room)
            .unwrap_or(i64::MAX)
            .min(self.settings.batch);
        ClaimPlan {
            batch,
            per_workspace: self.settings.per_workspace.min(batch).max(1),
            lease_seconds: self.settings.lease.as_secs_f64(),
        }
    }

    /// Leases one batch and runs it to the end. For tests and one-shot commands.
    ///
    /// # Errors
    ///
    /// The database error from leasing.
    pub async fn run_once(&self) -> Result<usize, sqlx::Error> {
        let rows =
            outbox::claim(&self.pool, &self.settings.worker_id, self.plan(usize::MAX)).await?;
        let count = rows.len();
        let permits = Arc::new(Semaphore::new(self.settings.concurrency.max(1)));
        let mut tasks = JoinSet::new();
        for row in rows {
            self.spawn(&mut tasks, &permits, row).await;
        }
        while tasks.join_next().await.is_some() {}
        Ok(count)
    }

    /// Runs until `shutdown` turns `true`, then drains.
    pub async fn run(&self, mut shutdown: watch::Receiver<bool>) {
        let permits = Arc::new(Semaphore::new(self.settings.concurrency.max(1)));
        let mut tasks: JoinSet<()> = JoinSet::new();
        while !*shutdown.borrow() {
            while tasks.try_join_next().is_some() {}
            let room = permits.available_permits();
            let rows = if room == 0 {
                Vec::new()
            } else {
                match outbox::claim(&self.pool, &self.settings.worker_id, self.plan(room)).await {
                    Ok(rows) => rows,
                    Err(error) => {
                        tracing::warn!(%error, "could not lease outbox rows");
                        Vec::new()
                    }
                }
            };
            let idle = rows.is_empty();
            for row in rows {
                self.spawn(&mut tasks, &permits, row).await;
            }
            if idle {
                tokio::select! {
                    () = tokio::time::sleep(self.settings.idle_poll) => {}
                    _ = shutdown.changed() => {}
                }
            }
        }
        self.drain(tasks).await;
    }

    async fn drain(&self, mut tasks: JoinSet<()>) {
        let finished = tokio::time::timeout(self.settings.grace, async {
            while tasks.join_next().await.is_some() {}
        })
        .await;
        if finished.is_err() {
            tasks.abort_all();
            while tasks.join_next().await.is_some() {}
        }
        let left: Vec<(Uuid, i64)> = self
            .in_flight
            .lock()
            .map_or_default(|held| held.iter().map(|(id, fence)| (*id, *fence)).collect());
        for (id, fence) in left {
            if let Err(error) = outbox::release(&self.pool, id, fence).await {
                tracing::warn!(%error, %id, "could not hand a lease back");
            }
        }
    }

    async fn spawn(&self, tasks: &mut JoinSet<()>, permits: &Arc<Semaphore>, row: Leased) {
        self.stats.claimed.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut held) = self.in_flight.lock() {
            held.insert(row.id, row.fence);
        }
        let Ok(permit) = Arc::clone(permits).acquire_owned().await else {
            return;
        };
        let handler = self
            .handlers
            .iter()
            .find(|h| h.topics().contains(&row.topic.as_str()))
            .cloned();
        let pool = self.pool.clone();
        let settings = self.settings.clone();
        let stats = Arc::clone(&self.stats);
        let in_flight = Arc::clone(&self.in_flight);
        tasks.spawn(async move {
            process(&pool, &settings, &stats, handler, &row).await;
            if let Ok(mut held) = in_flight.lock() {
                held.remove(&row.id);
            }
            drop(permit);
        });
    }
}

/// What running a handler under a heartbeat came to.
enum Outcome {
    Finished(Result<(), JobError>),
    LeaseLost,
}

async fn run_with_heartbeat(
    pool: &PgPool,
    settings: &Settings,
    stats: &Stats,
    handler: Arc<dyn Handler>,
    row: &Leased,
) -> Outcome {
    // The handler runs in its own task: a panic is then a result instead of a dead worker, and a
    // lost lease can stop it.
    let owned = row.clone();
    let mut work = tokio::spawn(async move { handler.handle(&owned).await });
    let mut beat = interval((settings.lease / 3).max(Duration::from_millis(50)));
    beat.set_missed_tick_behavior(MissedTickBehavior::Delay);
    beat.tick().await;
    loop {
        tokio::select! {
            joined = &mut work => {
                return Outcome::Finished(joined.unwrap_or_else(|failure| {
                    if failure.is_panic() {
                        stats.panicked.fetch_add(1, Ordering::Relaxed);
                    }
                    Err(JobError::Transient("the handler stopped before it finished".to_owned()))
                }));
            }
            _ = beat.tick() => {
                match outbox::renew(pool, row.id, row.fence, settings.lease.as_secs_f64()).await {
                    Ok(true) => {}
                    Ok(false) => {
                        work.abort();
                        return Outcome::LeaseLost;
                    }
                    Err(error) => tracing::warn!(%error, id = %row.id, "could not renew a lease"),
                }
            }
        }
    }
}

async fn process(
    pool: &PgPool,
    settings: &Settings,
    stats: &Stats,
    handler: Option<Arc<dyn Handler>>,
    row: &Leased,
) {
    let outcome = match handler {
        Some(handler) => run_with_heartbeat(pool, settings, stats, handler, row).await,
        None => Outcome::Finished(Err(JobError::Permanent(format!(
            "no handler takes `{}`",
            row.topic
        )))),
    };
    let settled = match outcome {
        Outcome::LeaseLost => {
            stats.lease_lost.fetch_add(1, Ordering::Relaxed);
            tracing::warn!(id = %row.id, topic = %row.topic, "lease lost; another worker has the event");
            return;
        }
        Outcome::Finished(Ok(())) => outbox::ack(pool, row.id, row.fence).await.map(|acked| {
            if acked {
                stats.done.fetch_add(1, Ordering::Relaxed);
            } else {
                stats.lease_lost.fetch_add(1, Ordering::Relaxed);
            }
        }),
        Outcome::Finished(Err(JobError::Permanent(why))) => {
            tracing::error!(id = %row.id, topic = %row.topic, %why, "event set aside");
            outbox::bury(pool, row.id, row.fence, &why).await.map(|buried| {
                if buried {
                    stats.dead.fetch_add(1, Ordering::Relaxed);
                }
            })
        }
        Outcome::Finished(Err(JobError::Transient(why))) => outbox::fail(
            pool,
            row.id,
            row.fence,
            &why,
            settings.max_attempts,
            settings.backoff_base.as_secs_f64(),
            settings.backoff_cap.as_secs_f64(),
        )
        .await
        .map(|failed| match failed {
            Failed::Retry => {
                stats.retried.fetch_add(1, Ordering::Relaxed);
            }
            Failed::Dead => {
                tracing::error!(id = %row.id, topic = %row.topic, %why, "event set aside after its last attempt");
                stats.dead.fetch_add(1, Ordering::Relaxed);
            }
            Failed::LeaseLost => {
                stats.lease_lost.fetch_add(1, Ordering::Relaxed);
            }
        }),
    };
    if let Err(error) = settled {
        // The row keeps its lease and is taken over when it lapses; the handler may run again.
        tracing::warn!(%error, id = %row.id, "could not record the outcome of an event");
    }
}
