//! Periodic maintenance: tasks that run on a timer, one runner at a time across every instance.
//!
//! Each task has a PostgreSQL advisory lock named after it. A run takes the lock without waiting;
//! an instance that does not get it skips that run, so two instances never run one task at once and
//! a task never queues behind itself. The lock belongs to the connection that took it: if the
//! process dies the database lets go of it, and a lock that cannot be released cleanly takes its
//! connection down with it.
//!
//! A task works in bounded batches ([`Context::drain`]): a backlog is worked off over several runs
//! rather than by one statement that holds locks for as long as it takes. A dry run counts what
//! would be done and changes nothing. On the shutdown signal a run stops between batches.

use std::{
    future::Future,
    pin::Pin,
    sync::Arc,
    time::{Duration, Instant},
};

use sqlx::{PgPool, Postgres, pool::PoolConnection};
use tokio::{
    sync::{OwnedSemaphorePermit, Semaphore, watch},
    task::{AbortHandle, JoinSet},
};

/// The first number of the advisory lock's key pair, so no other use of advisory locks in the
/// database (the API's one-number keys) can collide with a maintenance task.
const LOCK_CLASS: i32 = 0x534D_4E54;

/// The second number of a task's advisory lock: FNV-1a of its name, so it is the same in every
/// process and every release.
///
/// ```
/// use jobs::schedule::lock_key;
///
/// assert_eq!(lock_key("outbox"), lock_key("outbox"));
/// assert_ne!(lock_key("outbox"), lock_key("idempotency"));
/// ```
#[must_use]
pub fn lock_key(name: &str) -> i32 {
    let mut hash: u32 = 0x811c_9dc5;
    for byte in name.bytes() {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    i32::from_ne_bytes(hash.to_ne_bytes())
}

/// What a run came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Report {
    /// Rows removed or changed; in a dry run, rows that would have been.
    pub rows: u64,
    /// Statements made.
    pub batches: u32,
    /// Whether the run stopped with work left (the batch limit or the shutdown signal came first).
    pub more: bool,
}

/// What a task is told about the run.
#[derive(Clone)]
pub struct Context {
    /// The database.
    pub pool: PgPool,
    /// Count what would be done and change nothing.
    pub dry_run: bool,
    /// Rows one statement may touch.
    pub batch: i64,
    /// Statements one run may make.
    pub max_batches: u32,
    shutdown: watch::Receiver<bool>,
}

impl Context {
    /// A context for `pool`. For tests and one-off commands; the [`Scheduler`] makes its own.
    #[must_use]
    pub fn new(
        pool: PgPool,
        dry_run: bool,
        batch: i64,
        max_batches: u32,
        shutdown: watch::Receiver<bool>,
    ) -> Self {
        Self {
            pool,
            dry_run,
            batch: batch.max(1),
            max_batches: max_batches.max(1),
            shutdown,
        }
    }

    /// Whether the process was asked to stop.
    #[must_use]
    pub fn stopping(&self) -> bool {
        *self.shutdown.borrow()
    }

    /// Calls `step(limit)` until it touches fewer than `limit` rows, the run has made
    /// [`Context::max_batches`] statements, or the process is stopping. `step` makes one bounded
    /// statement and returns how many rows it touched. In a dry run it is called once, with
    /// `limit` as the most it should count.
    ///
    /// # Errors
    ///
    /// The first error `step` returns.
    pub async fn drain<F, Fut>(&self, mut step: F) -> Result<Report, sqlx::Error>
    where
        F: FnMut(i64, bool) -> Fut,
        Fut: Future<Output = Result<u64, sqlx::Error>>,
    {
        let mut report = Report::default();
        if self.dry_run {
            let cap = self.batch.saturating_mul(i64::from(self.max_batches));
            report.rows = step(cap, true).await?;
            report.batches = 1;
            report.more = i64::try_from(report.rows).is_ok_and(|n| n >= cap);
            return Ok(report);
        }
        loop {
            if self.stopping() || report.batches >= self.max_batches {
                report.more = true;
                return Ok(report);
            }
            let touched = step(self.batch, false).await?;
            report.rows += touched;
            report.batches += 1;
            if i64::try_from(touched).is_ok_and(|n| n < self.batch) {
                return Ok(report);
            }
        }
    }
}

/// What a task returns.
pub type TaskFuture<'a> = Pin<Box<dyn Future<Output = Result<Report, sqlx::Error>> + Send + 'a>>;

/// A piece of periodic maintenance.
pub trait Task: Send + Sync + 'static {
    /// A short stable name: the advisory lock's key, the metric's label, the log's subject.
    fn name(&self) -> &'static str;

    /// How long to wait between the end of one run and the start of the next.
    fn every(&self) -> Duration;

    /// Does one bounded run. It must be safe to run twice in a row and from two processes at
    /// once (the lock prevents the second, but a lock is not a reason to be careless), and it
    /// must honour [`Context::dry_run`].
    fn run<'a>(&'a self, ctx: &'a Context) -> TaskFuture<'a>;
}

/// What came of asking for one run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The task ran.
    Ran {
        /// What it did.
        report: Report,
        /// How long it took.
        elapsed: Duration,
    },
    /// Another instance holds the task's lock; this run was skipped.
    Skipped,
    /// The task failed or panicked; the next run tries again.
    Failed(String),
}

/// Told how each run went, so a metrics registry can count it.
pub trait Observer: Send + Sync + 'static {
    /// A run of `task` ended with `outcome`.
    fn finished(&self, task: &'static str, outcome: &Outcome);
}

/// An observer that counts nothing; the log still has every run.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoMetrics;

impl Observer for NoMetrics {
    fn finished(&self, _: &'static str, _: &Outcome) {}
}

/// How the scheduler runs its tasks.
#[derive(Debug, Clone, Copy)]
pub struct Settings {
    /// Count what would be done and change nothing.
    pub dry_run: bool,
    /// Rows one statement may touch.
    pub batch: i64,
    /// Statements one run may make.
    pub max_batches: u32,
    /// How long after start-up the first run of each task waits, so the tasks do not all begin at
    /// once; each task adds a share of this by its name.
    pub spread: Duration,
    /// Runs at once in this process. A run holds one connection for its lock and its task uses
    /// others, so the pool needs at least twice this; with fewer, runs wait their turn instead of
    /// starving each other of connections.
    pub concurrency: usize,
    /// The longest one run may take. A run past it is stopped and counts as failed, so a task
    /// stuck on the database cannot hold its lock for ever.
    pub timeout: Duration,
}

/// Runs tasks on their timers.
pub struct Scheduler {
    pool: PgPool,
    tasks: Vec<Arc<dyn Task>>,
    settings: Settings,
    observer: Arc<dyn Observer>,
    turns: Arc<Semaphore>,
}

impl Scheduler {
    /// A scheduler for `tasks`.
    #[must_use]
    pub fn new(
        pool: PgPool,
        tasks: Vec<Arc<dyn Task>>,
        settings: Settings,
        observer: Arc<dyn Observer>,
    ) -> Self {
        Self {
            pool,
            tasks,
            settings,
            observer,
            turns: Arc::new(Semaphore::new(settings.concurrency.max(1))),
        }
    }

    /// Runs every task on its timer until `shutdown` turns `true`; a run in progress stops between
    /// batches and is waited for.
    pub async fn run(&self, shutdown: watch::Receiver<bool>) {
        let mut loops = JoinSet::new();
        for task in &self.tasks {
            let shared = Shared {
                pool: self.pool.clone(),
                settings: self.settings,
                observer: Arc::clone(&self.observer),
                turns: Arc::clone(&self.turns),
            };
            let (task, shutdown) = (Arc::clone(task), shutdown.clone());
            loops.spawn(async move { keep(task, shared, shutdown).await });
        }
        while loops.join_next().await.is_some() {}
    }

    /// Runs the task called `name` once, now, and says how it went. `None` when there is no such
    /// task. For tests and one-off commands.
    pub async fn run_named(&self, name: &str, shutdown: watch::Receiver<bool>) -> Option<Outcome> {
        let task = self.tasks.iter().find(|t| t.name() == name)?;
        let shared = Shared {
            pool: self.pool.clone(),
            settings: self.settings,
            observer: Arc::clone(&self.observer),
            turns: Arc::clone(&self.turns),
        };
        let turn = Arc::clone(&shared.turns).acquire_owned().await.ok()?;
        Some(once(Arc::clone(task), &shared, turn, shutdown).await)
    }
}

/// What every run of every task needs.
struct Shared {
    pool: PgPool,
    settings: Settings,
    observer: Arc<dyn Observer>,
    turns: Arc<Semaphore>,
}

async fn keep(task: Arc<dyn Task>, shared: Shared, mut shutdown: watch::Receiver<bool>) {
    let share = lock_key(task.name()).unsigned_abs() % 1_000;
    let mut wait = shared.settings.spread * share / 1_000;
    loop {
        tokio::select! {
            () = tokio::time::sleep(wait) => {}
            _ = shutdown.changed() => {}
        }
        if *shutdown.borrow() {
            return;
        }
        let turn = tokio::select! {
            turn = Arc::clone(&shared.turns).acquire_owned() => turn,
            _ = shutdown.changed() => return,
        };
        let Ok(turn) = turn else { return };
        once(Arc::clone(&task), &shared, turn, shutdown.clone()).await;
        wait = task.every();
    }
}

async fn once(
    task: Arc<dyn Task>,
    shared: &Shared,
    _turn: OwnedSemaphorePermit,
    shutdown: watch::Receiver<bool>,
) -> Outcome {
    let (name, settings) = (task.name(), shared.settings);
    let outcome = match locked(&shared.pool, name, task, settings, shutdown).await {
        Ok(Some(outcome)) => outcome,
        Ok(None) => Outcome::Skipped,
        Err(error) => Outcome::Failed(error.to_string()),
    };
    match &outcome {
        Outcome::Ran { report, elapsed } => tracing::info!(
            task = name,
            rows = report.rows,
            batches = report.batches,
            more = report.more,
            dry_run = settings.dry_run,
            elapsed_ms = u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX),
            "maintenance task finished"
        ),
        Outcome::Skipped => tracing::debug!(task = name, "another instance is running this task"),
        Outcome::Failed(why) => tracing::warn!(task = name, %why, "maintenance task failed"),
    }
    shared.observer.finished(name, &outcome);
    outcome
}

/// A connection that holds a task's advisory lock. Dropped before the lock was confirmed released
/// (the run was cancelled, or the unlock failed), it closes the connection instead of returning
/// it to the pool still holding the lock, which would keep every later run out.
struct Held {
    conn: PoolConnection<Postgres>,
    released: bool,
}

impl Drop for Held {
    fn drop(&mut self) {
        if !self.released {
            self.conn.close_on_drop();
        }
    }
}

/// Stops the task's own thread of work when the run that started it is cancelled, so that the
/// lock is never given up while the work it guards carries on.
struct Stop(AbortHandle);

impl Drop for Stop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Runs the task under its advisory lock. `Ok(None)` when someone else holds it.
async fn locked(
    pool: &PgPool,
    name: &'static str,
    task: Arc<dyn Task>,
    settings: Settings,
    shutdown: watch::Receiver<bool>,
) -> Result<Option<Outcome>, sqlx::Error> {
    let key = lock_key(name);
    let mut held = Held {
        conn: pool.acquire().await?,
        released: false,
    };
    let got: bool = sqlx::query_scalar("select pg_try_advisory_lock($1, $2)")
        .bind(LOCK_CLASS)
        .bind(key)
        .fetch_one(&mut *held.conn)
        .await?;
    if !got {
        held.released = true;
        return Ok(None);
    }
    let context = Context::new(
        pool.clone(),
        settings.dry_run,
        settings.batch,
        settings.max_batches,
        shutdown,
    );
    let started = Instant::now();
    // In its own task, so that a panic is a failed run and not the end of the scheduler.
    let mut run = tokio::spawn(async move { task.run(&context).await });
    let _stop = Stop(run.abort_handle());
    let outcome = match tokio::time::timeout(settings.timeout, &mut run).await {
        Ok(Ok(Ok(report))) => Outcome::Ran {
            report,
            elapsed: started.elapsed(),
        },
        Ok(Ok(Err(error))) => Outcome::Failed(error.to_string()),
        Ok(Err(_)) => Outcome::Failed("the task panicked".to_owned()),
        Err(_) => {
            run.abort();
            Outcome::Failed("the task ran past its time limit".to_owned())
        }
    };
    let unlocked: Result<bool, _> = sqlx::query_scalar("select pg_advisory_unlock($1, $2)")
        .bind(LOCK_CLASS)
        .bind(key)
        .fetch_one(&mut *held.conn)
        .await;
    held.released = matches!(unlocked, Ok(true));
    Ok(Some(outcome))
}
