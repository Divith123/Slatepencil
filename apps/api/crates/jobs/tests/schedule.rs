//! Periodic maintenance against a private PostgreSQL: one runner per task across instances,
//! bounded batches, dry runs, time limits, cancellation and shutdown.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::too_many_lines
)]

use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicU32, Ordering},
    },
    time::Duration,
};

use jobs::schedule::{
    Context, NoMetrics, Observer, Outcome, Report, Scheduler, Settings, Task, TaskFuture,
};
use persistence::testing::TempPostgres;
use sqlx::PgPool;
use tokio::sync::{Notify, watch};

fn settings() -> Settings {
    Settings {
        dry_run: false,
        batch: 10,
        max_batches: 3,
        spread: Duration::ZERO,
        concurrency: 4,
        timeout: Duration::from_secs(30),
    }
}

async fn database(server: &TempPostgres) -> PgPool {
    let db = server.fresh_database().await.unwrap();
    let owner = server.owner_pool(&db).await.unwrap();
    sqlx::query("create table junk (id serial primary key, old boolean not null default true)")
        .execute(&owner)
        .await
        .unwrap();
    owner
}

async fn fill(owner: &PgPool, n: i32) {
    sqlx::query("insert into junk (old) select true from generate_series(1, $1)")
        .bind(n)
        .execute(owner)
        .await
        .unwrap();
}

async fn count(owner: &PgPool) -> i64 {
    sqlx::query_scalar("select count(*) from junk")
        .fetch_one(owner)
        .await
        .unwrap()
}

fn idle() -> watch::Receiver<bool> {
    watch::channel(false).1
}

/// Removes old rows of `junk` in bounded batches, as a real purge does.
struct Sweep {
    name: &'static str,
}

impl Task for Sweep {
    fn name(&self) -> &'static str {
        self.name
    }
    fn every(&self) -> Duration {
        Duration::from_millis(30)
    }
    fn run<'a>(&'a self, ctx: &'a Context) -> TaskFuture<'a> {
        Box::pin(async move {
            ctx.drain(|limit, dry| {
                let pool = ctx.pool.clone();
                async move {
                    if dry {
                        let n: i64 = sqlx::query_scalar(
                            "select count(*) from (select 1 from junk where old limit $1) c",
                        )
                        .bind(limit)
                        .fetch_one(&pool)
                        .await?;
                        return Ok(u64::try_from(n).unwrap_or(0));
                    }
                    let gone = sqlx::query(
                        "delete from junk where id in (select id from junk where old order by id limit $1 for update skip locked)",
                    )
                    .bind(limit)
                    .execute(&pool)
                    .await?;
                    Ok(gone.rows_affected())
                }
            })
            .await
        })
    }
}

/// Holds its run open until told to finish, to prove the lock is held meanwhile.
struct Slow {
    started: Arc<Notify>,
    finish: Arc<Notify>,
    runs: Arc<AtomicU32>,
}

impl Task for Slow {
    fn name(&self) -> &'static str {
        "slow"
    }
    fn every(&self) -> Duration {
        Duration::from_secs(3600)
    }
    fn run<'a>(&'a self, _: &'a Context) -> TaskFuture<'a> {
        Box::pin(async move {
            self.runs.fetch_add(1, Ordering::SeqCst);
            self.started.notify_one();
            self.finish.notified().await;
            Ok(Report::default())
        })
    }
}

enum Misbehaviour {
    Fails,
    Panics,
    Hangs,
}

struct Broken(Misbehaviour);

impl Task for Broken {
    fn name(&self) -> &'static str {
        "broken"
    }
    fn every(&self) -> Duration {
        Duration::from_secs(3600)
    }
    fn run<'a>(&'a self, _: &'a Context) -> TaskFuture<'a> {
        Box::pin(async move {
            match self.0 {
                Misbehaviour::Fails => Err(sqlx::Error::PoolTimedOut),
                Misbehaviour::Panics => panic!("a task that panics"),
                Misbehaviour::Hangs => std::future::pending().await,
            }
        })
    }
}

fn scheduler(pool: &PgPool, tasks: Vec<Arc<dyn Task>>, s: Settings) -> Scheduler {
    Scheduler::new(pool.clone(), tasks, s, Arc::new(NoMetrics))
}

fn ran(outcome: Option<Outcome>) -> Report {
    match outcome.expect("the task exists") {
        Outcome::Ran { report, .. } => report,
        other => panic!("expected a run, got {other:?}"),
    }
}

async fn a_backlog_is_worked_off_in_bounded_runs(server: &TempPostgres) {
    let owner = database(server).await;
    fill(&owner, 75).await;
    let tasks: Vec<Arc<dyn Task>> = vec![Arc::new(Sweep { name: "sweep" })];
    let scheduler = scheduler(&owner, tasks, settings());

    let first = ran(scheduler.run_named("sweep", idle()).await);
    assert_eq!((first.rows, first.batches, first.more), (30, 3, true));
    assert_eq!(
        count(&owner).await,
        45,
        "one run touches at most batch x max_batches rows"
    );

    let second = ran(scheduler.run_named("sweep", idle()).await);
    assert_eq!((second.rows, second.more), (30, true));
    let third = ran(scheduler.run_named("sweep", idle()).await);
    assert_eq!((third.rows, third.batches, third.more), (15, 2, false));
    assert_eq!(count(&owner).await, 0);

    let empty = ran(scheduler.run_named("sweep", idle()).await);
    assert_eq!((empty.rows, empty.batches, empty.more), (0, 1, false));
    assert!(scheduler.run_named("no-such-task", idle()).await.is_none());
}

async fn a_dry_run_counts_and_deletes_nothing(server: &TempPostgres) {
    let owner = database(server).await;
    fill(&owner, 100).await;
    let tasks: Vec<Arc<dyn Task>> = vec![Arc::new(Sweep { name: "sweep" })];
    let dry = Settings {
        dry_run: true,
        ..settings()
    };
    let scheduler = scheduler(&owner, tasks, dry);
    let report = ran(scheduler.run_named("sweep", idle()).await);
    assert_eq!(
        report.rows, 30,
        "it counts what one run would remove, capped like a run"
    );
    assert!(report.more);
    assert_eq!(count(&owner).await, 100);
    let few = database(server).await;
    fill(&few, 4).await;
    let tasks: Vec<Arc<dyn Task>> = vec![Arc::new(Sweep { name: "sweep" })];
    let report = ran(self::scheduler(&few, tasks, dry)
        .run_named("sweep", idle())
        .await);
    assert_eq!((report.rows, report.more), (4, false));
    assert_eq!(count(&few).await, 4);
}

async fn a_second_runner_is_kept_out_while_the_first_runs(server: &TempPostgres) {
    let owner = database(server).await;
    let (started, finish, runs) = (
        Arc::new(Notify::new()),
        Arc::new(Notify::new()),
        Arc::new(AtomicU32::new(0)),
    );
    let slow = || -> Arc<dyn Task> {
        Arc::new(Slow {
            started: started.clone(),
            finish: finish.clone(),
            runs: runs.clone(),
        })
    };
    // Two instances: two schedulers, each with its own pool, on the same database.
    let first = Arc::new(scheduler(&owner, vec![slow()], settings()));
    let other_pool = server
        .owner_pool(owner.connect_options().get_database().unwrap_or_default())
        .await
        .unwrap();
    let second = scheduler(&other_pool, vec![slow()], settings());

    let running = {
        let first = first.clone();
        tokio::spawn(async move { first.run_named("slow", idle()).await })
    };
    started.notified().await;
    assert_eq!(
        second.run_named("slow", idle()).await,
        Some(Outcome::Skipped),
        "the lock is held by the first instance"
    );
    assert_eq!(runs.load(Ordering::SeqCst), 1);

    finish.notify_one();
    assert!(matches!(running.await.unwrap(), Some(Outcome::Ran { .. })));
    let again = tokio::spawn({
        let finish = finish.clone();
        async move {
            tokio::time::sleep(Duration::from_millis(50)).await;
            finish.notify_one();
        }
    });
    assert!(matches!(
        second.run_named("slow", idle()).await,
        Some(Outcome::Ran { .. })
    ));
    again.await.unwrap();
    assert_eq!(
        runs.load(Ordering::SeqCst),
        2,
        "once it is over the lock is free"
    );
}

async fn tasks_do_not_lock_each_other_out(server: &TempPostgres) {
    let owner = database(server).await;
    fill(&owner, 5).await;
    let (started, finish) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
    let tasks: Vec<Arc<dyn Task>> = vec![
        Arc::new(Slow {
            started: started.clone(),
            finish: finish.clone(),
            runs: Arc::default(),
        }),
        Arc::new(Sweep { name: "sweep" }),
    ];
    let scheduler = Arc::new(scheduler(&owner, tasks, settings()));
    let slow = {
        let scheduler = scheduler.clone();
        tokio::spawn(async move { scheduler.run_named("slow", idle()).await })
    };
    started.notified().await;
    assert_eq!(ran(scheduler.run_named("sweep", idle()).await).rows, 5);
    finish.notify_one();
    slow.await.unwrap();
}

async fn a_failed_panicked_or_hung_run_gives_the_lock_back(server: &TempPostgres) {
    let owner = database(server).await;
    for (misbehaviour, expect) in [
        (Misbehaviour::Fails, "pool timed out"),
        (Misbehaviour::Panics, "panicked"),
        (Misbehaviour::Hangs, "time limit"),
    ] {
        let s = Settings {
            timeout: Duration::from_millis(300),
            ..settings()
        };
        let tasks: Vec<Arc<dyn Task>> = vec![Arc::new(Broken(misbehaviour))];
        let scheduler = scheduler(&owner, tasks, s);
        for _ in 0..2 {
            match scheduler.run_named("broken", idle()).await {
                Some(Outcome::Failed(why)) => assert!(why.contains(expect), "{why}"),
                other => panic!("expected a failed run, got {other:?}"),
            }
        }
        let held: i64 = sqlx::query_scalar(
            "select count(*) from pg_locks where locktype = 'advisory' and granted",
        )
        .fetch_one(&owner)
        .await
        .unwrap();
        assert_eq!(held, 0, "no advisory lock is left behind");
    }
}

async fn a_cancelled_run_does_not_leave_its_lock_in_the_pool(server: &TempPostgres) {
    let owner = database(server).await;
    let (started, finish, runs) = (
        Arc::new(Notify::new()),
        Arc::new(Notify::new()),
        Arc::new(AtomicU32::new(0)),
    );
    let tasks: Vec<Arc<dyn Task>> = vec![Arc::new(Slow {
        started: started.clone(),
        finish: finish.clone(),
        runs: runs.clone(),
    })];
    let scheduler = Arc::new(scheduler(&owner, tasks, settings()));
    let running = {
        let scheduler = scheduler.clone();
        tokio::spawn(async move { scheduler.run_named("slow", idle()).await })
    };
    started.notified().await;
    running.abort();
    let _ = running.await;
    tokio::time::sleep(Duration::from_millis(200)).await;

    let next = tokio::spawn({
        let finish = finish.clone();
        async move {
            tokio::time::sleep(Duration::from_millis(100)).await;
            finish.notify_one();
        }
    });
    assert!(
        matches!(
            scheduler.run_named("slow", idle()).await,
            Some(Outcome::Ran { .. })
        ),
        "the pool does not hand out a connection that still holds the lock"
    );
    next.await.unwrap();
}

async fn a_dead_instance_gives_up_its_lock_with_its_connection(server: &TempPostgres) {
    let owner = database(server).await;
    let (started, finish) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
    let tasks: Vec<Arc<dyn Task>> = vec![Arc::new(Slow {
        started: started.clone(),
        finish: finish.clone(),
        runs: Arc::default(),
    })];
    let first = Arc::new(scheduler(&owner, tasks, settings()));
    let running = {
        let first = first.clone();
        tokio::spawn(async move { first.run_named("slow", idle()).await })
    };
    started.notified().await;
    let killed: i64 = sqlx::query_scalar(
        "select count(pg_terminate_backend(pid)) from pg_locks where locktype = 'advisory' and granted",
    )
    .fetch_one(&owner)
    .await
    .unwrap();
    assert_eq!(killed, 1, "exactly one connection holds the lock");
    tokio::time::sleep(Duration::from_millis(200)).await;
    let held: i64 =
        sqlx::query_scalar("select count(*) from pg_locks where locktype = 'advisory' and granted")
            .fetch_one(&owner)
            .await
            .unwrap();
    assert_eq!(held, 0, "the database let go of it");
    finish.notify_one();
    let _ = running.await;
}

#[derive(Default)]
struct Tally(Mutex<Vec<(String, String)>>);

impl Observer for Tally {
    fn finished(&self, task: &'static str, outcome: &Outcome) {
        let kind = match outcome {
            Outcome::Ran { .. } => "ran",
            Outcome::Skipped => "skipped",
            Outcome::Failed(_) => "failed",
        };
        self.0
            .lock()
            .unwrap()
            .push((task.to_owned(), kind.to_owned()));
    }
}

async fn the_scheduler_repeats_tasks_and_stops_cleanly(server: &TempPostgres) {
    let owner = database(server).await;
    fill(&owner, 40).await;
    let tally = Arc::new(Tally::default());
    let tasks: Vec<Arc<dyn Task>> = vec![Arc::new(Sweep { name: "sweep" })];
    let scheduler = Arc::new(Scheduler::new(
        owner.clone(),
        tasks,
        Settings {
            max_batches: 1,
            ..settings()
        },
        tally.clone(),
    ));
    let (stop, signal) = watch::channel(false);
    let looping = tokio::spawn({
        let scheduler = scheduler.clone();
        async move { scheduler.run(signal).await }
    });
    tokio::time::timeout(Duration::from_secs(10), async {
        while count(&owner).await > 0 {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the repeated runs empty the table, ten rows at a time");
    stop.send(true).unwrap();
    tokio::time::timeout(Duration::from_secs(5), looping)
        .await
        .expect("it stops when told to")
        .unwrap();
    let seen = tally.0.lock().unwrap();
    assert!(seen.len() >= 4 && seen.iter().all(|(t, k)| t == "sweep" && k == "ran"));
}

async fn a_run_stops_between_batches_when_the_process_is_stopping(server: &TempPostgres) {
    let owner = database(server).await;
    fill(&owner, 100).await;
    let tasks: Vec<Arc<dyn Task>> = vec![Arc::new(Sweep { name: "sweep" })];
    let s = Settings {
        max_batches: 50,
        ..settings()
    };
    let scheduler = scheduler(&owner, tasks, s);
    let (_stop, signal) = watch::channel(true);
    let report = ran(scheduler.run_named("sweep", signal).await);
    assert_eq!((report.rows, report.more), (0, true));
    assert_eq!(count(&owner).await, 100);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn periodic_maintenance() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    a_backlog_is_worked_off_in_bounded_runs(&server).await;
    a_dry_run_counts_and_deletes_nothing(&server).await;
    a_second_runner_is_kept_out_while_the_first_runs(&server).await;
    tasks_do_not_lock_each_other_out(&server).await;
    a_failed_panicked_or_hung_run_gives_the_lock_back(&server).await;
    a_cancelled_run_does_not_leave_its_lock_in_the_pool(&server).await;
    a_dead_instance_gives_up_its_lock_with_its_connection(&server).await;
    the_scheduler_repeats_tasks_and_stops_cleanly(&server).await;
    a_run_stops_between_batches_when_the_process_is_stopping(&server).await;
}
