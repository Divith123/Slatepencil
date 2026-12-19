//! The outbox worker against a private PostgreSQL: delivery, crashes, fencing, fairness, shutdown.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

use jobs::{HandleFuture, Handler, JobError, Leased, Settings, Worker};
use persistence::{
    outbox::{self, ClaimPlan},
    testing::TempPostgres,
};
use sqlx::PgPool;
use tokio::sync::{Notify, watch};

async fn workspace(owner: &PgPool, id: &str) {
    let user = format!("u-{id}");
    sqlx::query("insert into \"user\" (id, name, email) values ($1, 'T', $2)")
        .bind(&user)
        .bind(format!("{user}@example.test"))
        .execute(owner)
        .await
        .unwrap();
    sqlx::query("insert into workspace (id, user_id, name) values ($1, $2, 'W')")
        .bind(id)
        .bind(&user)
        .execute(owner)
        .await
        .unwrap();
}

async fn events(owner: &PgPool, workspace: &str, topic: &str, n: i64) {
    sqlx::query(
        "insert into outbox_event (workspace_id, topic, aggregate_type, aggregate_id, payload)
         select $1, $2, 'thing', 'x' || g, '{}'::jsonb from generate_series(1, $3) g",
    )
    .bind(workspace)
    .bind(topic)
    .bind(n)
    .execute(owner)
    .await
    .unwrap();
}

async fn state(owner: &PgPool, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(owner).await.unwrap()
}

fn quick(name: &str) -> Settings {
    let mut s = Settings::new(name);
    s.idle_poll = Duration::from_millis(20);
    s.lease = Duration::from_millis(600);
    s.backoff_base = Duration::from_millis(10);
    s.backoff_cap = Duration::from_millis(20);
    s.grace = Duration::from_millis(300);
    s
}

/// Records its effect in a table keyed on the event, as a real handler must.
struct Recorder {
    owner: PgPool,
    runs: AtomicU64,
}

impl Handler for Recorder {
    fn topics(&self) -> &'static [&'static str] {
        &["thing.happened"]
    }
    fn handle<'a>(&'a self, event: &'a Leased) -> HandleFuture<'a> {
        Box::pin(async move {
            self.runs.fetch_add(1, Ordering::SeqCst);
            sqlx::query("insert into effect (event_id) values ($1) on conflict do nothing")
                .bind(event.id)
                .execute(&self.owner)
                .await
                .map_err(|e| JobError::Transient(e.to_string()))?;
            Ok(())
        })
    }
}

async fn with_effects(server: &TempPostgres) -> PgPool {
    let db = server.fresh_database().await.unwrap();
    let owner = server.owner_pool(&db).await.unwrap();
    sqlx::query("create table effect (event_id uuid primary key)")
        .execute(&owner)
        .await
        .unwrap();
    workspace(&owner, "w-a").await;
    workspace(&owner, "w-b").await;
    owner
}

async fn delivered_once_and_acknowledged(server: &TempPostgres) {
    let owner = with_effects(server).await;
    events(&owner, "w-a", "thing.happened", 25).await;
    let handler = Arc::new(Recorder {
        owner: owner.clone(),
        runs: AtomicU64::new(0),
    });
    let worker = Worker::new(owner.clone(), vec![handler.clone()], quick("w1"));
    while worker.run_once().await.unwrap() > 0 {}
    assert_eq!(
        state(
            &owner,
            "select count(*) from outbox_event where delivered_at is not null"
        )
        .await,
        25
    );
    assert_eq!(state(&owner, "select count(*) from effect").await, 25);
    assert_eq!(worker.stats().done.load(Ordering::SeqCst), 25);
}

async fn the_same_event_a_thousand_times_changes_nothing(server: &TempPostgres) {
    let owner = with_effects(server).await;
    events(&owner, "w-a", "thing.happened", 1).await;
    let handler = Arc::new(Recorder {
        owner: owner.clone(),
        runs: AtomicU64::new(0),
    });
    let worker = Worker::new(owner.clone(), vec![handler.clone()], quick("w1"));
    for _ in 0..1000 {
        // As after a restore or a replay: the row is made ready again and runs once more.
        sqlx::query("update outbox_event set delivered_at = null, leased_by = null, lease_expires_at = null, available_at = now()")
            .execute(&owner)
            .await
            .unwrap();
        worker.run_once().await.unwrap();
    }
    assert_eq!(
        handler.runs.load(Ordering::SeqCst),
        1000,
        "it did run every time"
    );
    assert_eq!(
        state(&owner, "select count(*) from effect").await,
        1,
        "and the effect happened once"
    );
}

/// Does its effect, then waits forever: the worker that runs it is killed before it can acknowledge.
struct EffectThenHang {
    owner: PgPool,
    hang: AtomicBool,
}

impl Handler for EffectThenHang {
    fn topics(&self) -> &'static [&'static str] {
        &["thing.happened"]
    }
    fn handle<'a>(&'a self, event: &'a Leased) -> HandleFuture<'a> {
        Box::pin(async move {
            sqlx::query("insert into effect (event_id) values ($1) on conflict do nothing")
                .bind(event.id)
                .execute(&self.owner)
                .await
                .map_err(|e| JobError::Transient(e.to_string()))?;
            if self.hang.load(Ordering::SeqCst) {
                std::future::pending::<()>().await;
            }
            Ok(())
        })
    }
}

async fn a_worker_killed_after_the_effect_is_replaced_without_a_second_effect(
    server: &TempPostgres,
) {
    let owner = with_effects(server).await;
    events(&owner, "w-a", "thing.happened", 1).await;
    let hanging = Arc::new(EffectThenHang {
        owner: owner.clone(),
        hang: AtomicBool::new(true),
    });
    let first = Worker::new(owner.clone(), vec![hanging.clone()], quick("doomed"));
    let (stop, rx) = watch::channel(false);
    let task = tokio::spawn(async move { first.run(rx).await });
    tokio::time::timeout(Duration::from_secs(5), async {
        while state(&owner, "select count(*) from effect").await == 0 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    // The process dies here: no acknowledgement, no heartbeat, no release.
    task.abort();
    let _ = task.await;
    drop(stop);
    assert_eq!(
        state(
            &owner,
            "select count(*) from outbox_event where delivered_at is null and leased_by = 'doomed'"
        )
        .await,
        1
    );

    tokio::time::sleep(Duration::from_millis(700)).await; // the lease lapses
    hanging.hang.store(false, Ordering::SeqCst);
    let second = Worker::new(owner.clone(), vec![hanging.clone()], quick("replacement"));
    assert_eq!(
        second.run_once().await.unwrap(),
        1,
        "the replacement takes the event over"
    );
    assert_eq!(
        state(
            &owner,
            "select count(*) from outbox_event where delivered_at is not null"
        )
        .await,
        1
    );
    assert_eq!(
        state(&owner, "select count(*) from effect").await,
        1,
        "the effect was not repeated"
    );
    assert_eq!(
        state(&owner, "select attempts::bigint from outbox_event").await,
        2
    );
}

struct Watched {
    started: Notify,
    cancelled: Arc<AtomicBool>,
}

struct SetOnDrop(Arc<AtomicBool>);
impl Drop for SetOnDrop {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

impl Handler for Watched {
    fn topics(&self) -> &'static [&'static str] {
        &["thing.happened"]
    }
    fn handle<'a>(&'a self, _event: &'a Leased) -> HandleFuture<'a> {
        Box::pin(async move {
            let _guard = SetOnDrop(Arc::clone(&self.cancelled));
            self.started.notify_one();
            std::future::pending::<()>().await;
            Ok(())
        })
    }
}

async fn a_worker_that_lost_its_lease_stops_and_cannot_acknowledge(server: &TempPostgres) {
    let owner = with_effects(server).await;
    events(&owner, "w-a", "thing.happened", 1).await;
    let cancelled = Arc::new(AtomicBool::new(false));
    let handler = Arc::new(Watched {
        started: Notify::new(),
        cancelled: cancelled.clone(),
    });
    let worker = Arc::new(Worker::new(
        owner.clone(),
        vec![handler.clone()],
        quick("slow"),
    ));
    let running = {
        let worker = worker.clone();
        tokio::spawn(async move { worker.run_once().await })
    };
    handler.started.notified().await;
    // Another worker takes the row over: the fence moves on.
    sqlx::query("update outbox_event set fence = fence + 1, leased_by = 'other'")
        .execute(&owner)
        .await
        .unwrap();
    tokio::time::timeout(Duration::from_secs(5), running)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert!(
        cancelled.load(Ordering::SeqCst),
        "the handler was stopped when the lease was lost"
    );
    assert_eq!(worker.stats().lease_lost.load(Ordering::SeqCst), 1);
    assert_eq!(
        state(
            &owner,
            "select count(*) from outbox_event where delivered_at is not null"
        )
        .await,
        0,
        "and nothing was acknowledged"
    );
    assert_eq!(
        state(
            &owner,
            "select count(*) from outbox_event where leased_by = 'other'"
        )
        .await,
        1,
        "the new holder's lease is untouched"
    );
}

struct Fails {
    kind: fn() -> JobError,
}

impl Handler for Fails {
    fn topics(&self) -> &'static [&'static str] {
        &["thing.happened"]
    }
    fn handle<'a>(&'a self, _event: &'a Leased) -> HandleFuture<'a> {
        Box::pin(async move { Err((self.kind)()) })
    }
}

struct Panics;
impl Handler for Panics {
    fn topics(&self) -> &'static [&'static str] {
        &["thing.happened"]
    }
    fn handle<'a>(&'a self, _event: &'a Leased) -> HandleFuture<'a> {
        #[allow(clippy::panic)] // the worker must survive a handler that panics
        Box::pin(async move { panic!("boom") })
    }
}

async fn failures_retry_then_are_set_aside(server: &TempPostgres) {
    let owner = with_effects(server).await;
    events(&owner, "w-a", "thing.happened", 1).await;
    let mut settings = quick("w");
    settings.max_attempts = 3;
    let worker = Worker::new(
        owner.clone(),
        vec![Arc::new(Fails {
            kind: || JobError::Transient("receiver down".into()),
        })],
        settings,
    );
    for _ in 0..3 {
        tokio::time::sleep(Duration::from_millis(40)).await;
        worker.run_once().await.unwrap();
    }
    let (attempts, dead, error): (i32, bool, Option<String>) =
        sqlx::query_as("select attempts, dead_at is not null, last_error from outbox_event")
            .fetch_one(&owner)
            .await
            .unwrap();
    assert_eq!(
        (attempts, dead, error.as_deref()),
        (3, true, Some("receiver down")),
        "set aside after its last attempt, with the reason"
    );
    assert_eq!(worker.stats().retried.load(Ordering::SeqCst), 2);
    assert_eq!(worker.stats().dead.load(Ordering::SeqCst), 1);
    assert_eq!(
        worker.run_once().await.unwrap(),
        0,
        "a dead event is not leased again"
    );
}

async fn what_can_never_work_is_set_aside_at_once(server: &TempPostgres) {
    let owner = with_effects(server).await;
    events(&owner, "w-a", "thing.happened", 1).await;
    events(&owner, "w-a", "nobody.listens", 1).await;
    let worker = Worker::new(
        owner.clone(),
        vec![Arc::new(Fails {
            kind: || JobError::Permanent("malformed".into()),
        })],
        quick("w"),
    );
    assert_eq!(worker.run_once().await.unwrap(), 2);
    let rows: Vec<(String, i32, Option<String>)> = sqlx::query_as("select topic, attempts, last_error from outbox_event where dead_at is not null order by topic").fetch_all(&owner).await.unwrap();
    assert_eq!(
        rows,
        vec![
            (
                "nobody.listens".to_owned(),
                1,
                Some("no handler takes `nobody.listens`".to_owned())
            ),
            ("thing.happened".to_owned(), 1, Some("malformed".to_owned()))
        ]
    );
}

async fn a_panicking_handler_is_a_failed_attempt_not_a_dead_worker(server: &TempPostgres) {
    let owner = with_effects(server).await;
    events(&owner, "w-a", "thing.happened", 2).await;
    let worker = Worker::new(owner.clone(), vec![Arc::new(Panics)], quick("w"));
    assert_eq!(worker.run_once().await.unwrap(), 2);
    assert_eq!(worker.stats().panicked.load(Ordering::SeqCst), 2);
    assert_eq!(
        state(
            &owner,
            "select count(*) from outbox_event where last_error is not null and dead_at is null"
        )
        .await,
        2
    );
    assert_eq!(
        state(
            &owner,
            "select count(*) from outbox_event where delivered_at is not null"
        )
        .await,
        0
    );
}

async fn one_workspace_cannot_starve_the_others(server: &TempPostgres) {
    let owner = with_effects(server).await;
    events(&owner, "w-a", "thing.happened", 5000).await;
    events(&owner, "w-b", "thing.happened", 4).await;
    let plan = ClaimPlan {
        batch: 30,
        per_workspace: 10,
        lease_seconds: 30.0,
    };
    let first = outbox::claim(&owner, "fair", plan).await.unwrap();
    let from_b = first.iter().filter(|e| e.workspace_id == "w-b").count();
    let from_a = first.iter().filter(|e| e.workspace_id == "w-a").count();
    assert_eq!(
        (from_b, from_a),
        (4, 10),
        "the small workspace is served in the first batch, and the flood takes only its share"
    );
    let unfair = outbox::claim(&owner, "greedy", ClaimPlan::oldest(30, 30.0))
        .await
        .unwrap();
    assert!(
        unfair.iter().all(|e| e.workspace_id == "w-a"),
        "without the cap the flood would have taken the whole batch"
    );
}

async fn a_hundred_thousand_queued_events_drain_and_stay_fair(server: &TempPostgres) {
    let owner = with_effects(server).await;
    events(&owner, "w-a", "thing.happened", 100_000).await;
    events(&owner, "w-b", "thing.happened", 50).await;
    let plan = ClaimPlan {
        batch: 100,
        per_workspace: 25,
        lease_seconds: 30.0,
    };
    let started = Instant::now();
    let first = outbox::claim(&owner, "fair", plan).await.unwrap();
    let took = started.elapsed();
    assert_eq!(first.iter().filter(|e| e.workspace_id == "w-b").count(), 25);
    assert!(
        took < Duration::from_secs(5),
        "one claim over 100,050 queued rows took {took:?}"
    );
    println!("claim over 100,050 queued rows: {took:?}");

    let handler = Arc::new(Recorder {
        owner: owner.clone(),
        runs: AtomicU64::new(0),
    });
    let mut settings = quick("drain");
    settings.batch = 500;
    settings.per_workspace = 250;
    let worker = Worker::new(owner.clone(), vec![handler], settings);
    sqlx::query("update outbox_event set leased_by = null, lease_expires_at = null, attempts = 0")
        .execute(&owner)
        .await
        .unwrap();
    let mut rounds = 0;
    while worker.run_once().await.unwrap() > 0 {
        rounds += 1;
        if rounds == 4 {
            // Four rounds in, the small workspace has been served completely.
            assert_eq!(state(&owner, "select count(*) from outbox_event where workspace_id = 'w-b' and delivered_at is not null").await, 50);
            break;
        }
    }
}

struct Blocks {
    entered: Notify,
}

impl Handler for Blocks {
    fn topics(&self) -> &'static [&'static str] {
        &["thing.happened"]
    }
    fn handle<'a>(&'a self, _event: &'a Leased) -> HandleFuture<'a> {
        Box::pin(async move {
            self.entered.notify_waiters();
            std::future::pending::<()>().await;
            Ok(())
        })
    }
}

async fn shutdown_stops_leasing_and_hands_unfinished_leases_back(server: &TempPostgres) {
    let owner = with_effects(server).await;
    events(&owner, "w-a", "thing.happened", 3).await;
    let blocks = Arc::new(Blocks {
        entered: Notify::new(),
    });
    let mut settings = quick("closing");
    settings.concurrency = 1;
    let worker = Worker::new(owner.clone(), vec![blocks.clone()], settings);
    let (stop, rx) = watch::channel(false);
    let entered = blocks.entered.notified();
    let task = tokio::spawn(async move { worker.run(rx).await });
    entered.await;
    stop.send(true).unwrap();
    tokio::time::timeout(Duration::from_secs(5), task)
        .await
        .expect("the worker stopped within its grace")
        .unwrap();
    assert_eq!(state(&owner, "select count(*) from outbox_event where leased_by is not null or lease_expires_at is not null").await, 0, "every lease was handed back");
    assert_eq!(
        state(
            &owner,
            "select count(*) from outbox_event where delivered_at is null and dead_at is null"
        )
        .await,
        3,
        "nothing was lost"
    );
    assert_eq!(
        state(
            &owner,
            "select coalesce(max(attempts), 0)::bigint from outbox_event"
        )
        .await,
        0,
        "and an attempt that never finished is not counted"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_outbox_worker() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    delivered_once_and_acknowledged(&server).await;
    the_same_event_a_thousand_times_changes_nothing(&server).await;
    a_worker_killed_after_the_effect_is_replaced_without_a_second_effect(&server).await;
    a_worker_that_lost_its_lease_stops_and_cannot_acknowledge(&server).await;
    failures_retry_then_are_set_aside(&server).await;
    what_can_never_work_is_set_aside_at_once(&server).await;
    a_panicking_handler_is_a_failed_attempt_not_a_dead_worker(&server).await;
    one_workspace_cannot_starve_the_others(&server).await;
    a_hundred_thousand_queued_events_drain_and_stay_fair(&server).await;
    shutdown_stops_leasing_and_hands_unfinished_leases_back(&server).await;
}
