//! The maintenance tasks against a private PostgreSQL: they remove exactly what is due, in bounded
//! runs, change nothing in a dry run, and never run twice at once.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::too_many_lines
)]

use std::{sync::Arc, time::Duration};

use domain_operations::retention::{IDEMPOTENCY_KEEP_DAYS, SECRET_KEEP_DAYS};
use jobs::schedule::{Observer, Outcome, Report, Scheduler, Settings};
use maintenance::{metrics::Metrics, tasks};
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::watch;

fn settings(batch: i64, max_batches: u32, dry_run: bool) -> Settings {
    Settings {
        dry_run,
        batch,
        max_batches,
        spread: Duration::ZERO,
        concurrency: 2,
        timeout: Duration::from_secs(60),
    }
}

fn scheduler(pool: &PgPool, s: Settings) -> (Scheduler, Arc<Metrics>) {
    let metrics = Arc::new(Metrics::new());
    let observer = Arc::clone(&metrics) as Arc<dyn Observer>;
    (
        Scheduler::new(pool.clone(), tasks::all(), s, observer),
        metrics,
    )
}

fn idle() -> watch::Receiver<bool> {
    watch::channel(false).1
}

async fn run(scheduler: &Scheduler, name: &str) -> Outcome {
    scheduler
        .run_named(name, idle())
        .await
        .expect("the task exists")
}

fn report(outcome: Outcome) -> Report {
    match outcome {
        Outcome::Ran { report, .. } => report,
        other => panic!("expected a run, got {other:?}"),
    }
}

async fn n(pool: &PgPool, sql: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned()))
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn exec(pool: &PgPool, sql: &str) {
    sqlx::query(sqlx::AssertSqlSafe(sql.to_owned()))
        .execute(pool)
        .await
        .unwrap();
}

/// A database with one institution and rows of every kind, old and new.
async fn seeded(server: &TempPostgres) -> PgPool {
    let db = server.fresh_database().await.unwrap();
    let pool = server.owner_pool(&db).await.unwrap();
    exec(
        &pool,
        "insert into \"user\" (id, name, email) values ('u', 'T', 'u@example.test')",
    )
    .await;
    exec(
        &pool,
        "insert into workspace (id, user_id, name) values ('w', 'u', 'W')",
    )
    .await;

    exec(&pool, "insert into idempotency_key (workspace_id, operation, key, payload_hash, resource_type, resource_id, expires_at)
                 select 'w', 'op', 'old-' || g, 'h', 'thing', 'r', now() - interval '1 day' from generate_series(1, 25) g").await;
    exec(&pool, "insert into idempotency_key (workspace_id, operation, key, payload_hash, resource_type, resource_id)
                 select 'w', 'op', 'new-' || g, 'h', 'thing', 'r' from generate_series(1, 5) g").await;

    let event = "insert into outbox_event (workspace_id, topic, aggregate_type, aggregate_id, payload, created_at, delivered_at, dead_at)";
    exec(&pool, &format!("{event} select 'w', 'x.done', 't', 'old-' || g, '{{}}', now() - interval '20 days', now() - interval '15 days', null from generate_series(1, 25) g")).await;
    exec(&pool, &format!("{event} select 'w', 'x.done', 't', 'new-' || g, '{{}}', now() - interval '2 days', now() - interval '1 day', null from generate_series(1, 3) g")).await;
    exec(&pool, &format!("{event} select 'w', 'x.dead', 't', 'old-' || g, '{{}}', now() - interval '100 days', null, now() - interval '91 days' from generate_series(1, 5) g")).await;
    exec(&pool, &format!("{event} select 'w', 'x.dead', 't', 'new-' || g, '{{}}', now() - interval '10 days', null, now() - interval '9 days' from generate_series(1, 2) g")).await;
    exec(&pool, &format!("{event} values ('w', 'x.waiting', 't', 'pending', '{{}}', now() - interval '200 days', null, null)")).await;

    let tokens = "insert into outbox_event (workspace_id, topic, aggregate_type, aggregate_id, payload, created_at, dead_at)";
    exec(&pool, &format!("{tokens} select 'w', 'invitation.issued', 'invitation', 'old-' || g, '{{\"email\": \"a@b.test\", \"token\": \"SECRET\"}}', now() - interval '8 days', now() - interval '7 days' from generate_series(1, 12) g")).await;
    exec(&pool, &format!("{tokens} values ('w', 'invitation.sent', 'invitation', 'old-sealed', '{{\"email\": \"a@b.test\", \"sealedToken\": \"SEALED\"}}', now() - interval '9 days', null)")).await;
    exec(&pool, &format!("{tokens} values ('w', 'invitation.issued', 'invitation', 'new', '{{\"token\": \"FRESH\"}}', now() - interval '1 day', null)")).await;
    exec(&pool, &format!("{tokens} values ('w', 'invitation.issued', 'invitation', 'sent', '{{\"mailed\": [\"x\"]}}', now() - interval '30 days', null)")).await;
    exec(&pool, &format!("{tokens} values ('w', 'other.thing', 'thing', 'other', '{{\"token\": \"NOT-OURS\"}}', now() - interval '30 days', null)")).await;

    exec(
        &pool,
        "insert into integration_webhook (id, workspace_id, name, url, events, secret, secret_hint)
                 values ('h', 'w', 'Hook', 'http://127.0.0.1:1/x', '[]', 'sealed', 'hint')",
    )
    .await;
    let delivery = "insert into integration_delivery (id, workspace_id, webhook_id, event_id, type, payload, status, created_at)";
    exec(&pool, &format!("{delivery} select 'old-' || g, 'w', 'h', 'e-old-' || g, 't', '{{}}', 'delivered', (now() at time zone 'utc') - interval '31 days' from generate_series(1, 12) g")).await;
    exec(&pool, &format!("{delivery} select 'new-' || g, 'w', 'h', 'e-new-' || g, 't', '{{}}', 'delivered', (now() at time zone 'utc') - interval '2 days' from generate_series(1, 2) g")).await;

    exec(
        &pool,
        "insert into form (id, workspace_id, name) values ('f', 'w', 'Form')",
    )
    .await;
    let answer = "insert into form_response (id, form_id, version, expires_at)";
    exec(&pool, &format!("{answer} select 'old-' || g, 'f', 1, (now() at time zone 'utc') - interval '1 minute' from generate_series(1, 12) g")).await;
    exec(&pool, &format!("{answer} select 'new-' || g, 'f', 1, (now() at time zone 'utc') + interval '30 days' from generate_series(1, 2) g")).await;
    pool
}

async fn each_task_forgets_what_is_due_and_only_that(server: &TempPostgres) {
    let pool = seeded(server).await;
    let (scheduler, _) = scheduler(&pool, settings(1000, 50, false));

    assert_eq!(report(run(&scheduler, "idempotency-keys").await).rows, 25);
    assert_eq!(
        n(
            &pool,
            "select count(*) from idempotency_key where key like 'new-%'"
        )
        .await,
        5
    );
    assert_eq!(n(&pool, "select count(*) from idempotency_key").await, 5);

    assert_eq!(report(run(&scheduler, "outbox-delivered").await).rows, 25);
    assert_eq!(
        n(
            &pool,
            "select count(*) from outbox_event where topic = 'x.done'"
        )
        .await,
        3
    );

    assert_eq!(report(run(&scheduler, "outbox-dead").await).rows, 5);
    assert_eq!(
        n(
            &pool,
            "select count(*) from outbox_event where topic = 'x.dead'"
        )
        .await,
        2
    );
    assert_eq!(
        n(
            &pool,
            "select count(*) from outbox_event where topic = 'x.waiting'"
        )
        .await,
        1,
        "an event nobody finished is not forgotten"
    );

    assert_eq!(report(run(&scheduler, "webhook-deliveries").await).rows, 12);
    assert_eq!(
        n(&pool, "select count(*) from integration_delivery").await,
        2
    );

    assert_eq!(report(run(&scheduler, "form-answers").await).rows, 12);
    assert_eq!(
        n(
            &pool,
            "select count(*) from form_response where id like 'new-%'"
        )
        .await,
        2
    );
    assert_eq!(
        n(&pool, "select count(*) from form").await,
        1,
        "only the answers go"
    );

    // A second pass finds nothing.
    for name in [
        "idempotency-keys",
        "outbox-delivered",
        "outbox-dead",
        "webhook-deliveries",
        "form-answers",
    ] {
        assert_eq!(report(run(&scheduler, name).await).rows, 0, "{name}");
    }
}

async fn tokens_are_removed_from_old_events_and_nothing_else(server: &TempPostgres) {
    let pool = seeded(server).await;
    let (scheduler, _) = scheduler(&pool, settings(5, 10, false));
    let before: Value =
        sqlx::query_scalar("select payload from outbox_event where aggregate_id = 'old-sealed'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(before["sealedToken"], "SEALED");

    let done = report(run(&scheduler, "outbox-secrets").await);
    assert_eq!(
        (done.rows, done.batches, done.more),
        (13, 3, false),
        "twelve plain and one sealed, five at a time"
    );

    let held = n(
        &pool,
        "select count(*) from outbox_event where payload ?| array['token', 'sealedToken']",
    )
    .await;
    assert_eq!(
        held, 2,
        "the fresh invitation and the other topic keep theirs"
    );
    let fresh: Value =
        sqlx::query_scalar("select payload from outbox_event where aggregate_id = 'new'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        fresh,
        json!({"token": "FRESH"}),
        "a token that still opens something stays"
    );
    let other: Value =
        sqlx::query_scalar("select payload from outbox_event where aggregate_id = 'other'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        other,
        json!({"token": "NOT-OURS"}),
        "only invitation events are touched"
    );
    let scrubbed: Value =
        sqlx::query_scalar("select payload from outbox_event where topic = 'invitation.issued' and aggregate_id = 'old-1'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        scrubbed,
        json!({"email": "a@b.test"}),
        "the rest of the event is kept"
    );
    assert_eq!(n(&pool, "select count(*) from outbox_event where topic in ('invitation.issued', 'invitation.sent')").await, 15);
    assert_eq!(report(run(&scheduler, "outbox-secrets").await).rows, 0);
    assert_eq!(SECRET_KEEP_DAYS, 7);
}

async fn a_run_is_bounded_and_the_backlog_is_worked_off_over_several(server: &TempPostgres) {
    let pool = seeded(server).await;
    let (scheduler, _) = scheduler(&pool, settings(10, 2, false));
    let first = report(run(&scheduler, "idempotency-keys").await);
    assert_eq!((first.rows, first.batches, first.more), (20, 2, true));
    assert_eq!(n(&pool, "select count(*) from idempotency_key").await, 10);
    let second = report(run(&scheduler, "idempotency-keys").await);
    assert_eq!((second.rows, second.more), (5, false));
    assert_eq!(n(&pool, "select count(*) from idempotency_key").await, 5);
}

async fn a_dry_run_counts_and_deletes_nothing(server: &TempPostgres) {
    let pool = seeded(server).await;
    let (scheduler, _) = scheduler(&pool, settings(10, 2, true));
    let tables = "(select count(*) from idempotency_key) + (select count(*) from outbox_event)
                  + (select count(*) from integration_delivery) + (select count(*) from form_response)";
    let before = n(&pool, &format!("select {tables}")).await;
    let secrets_before = n(
        &pool,
        "select count(*) from outbox_event where payload ?| array['token', 'sealedToken']",
    )
    .await;
    let mut would = Vec::new();
    for name in [
        "idempotency-keys",
        "outbox-delivered",
        "outbox-dead",
        "outbox-secrets",
        "webhook-deliveries",
        "form-answers",
    ] {
        would.push((name, report(run(&scheduler, name).await)));
    }
    assert_eq!(
        n(&pool, &format!("select {tables}")).await,
        before,
        "nothing was deleted"
    );
    assert_eq!(
        n(
            &pool,
            "select count(*) from outbox_event where payload ?| array['token', 'sealedToken']"
        )
        .await,
        secrets_before,
        "no token was removed"
    );
    let rows: Vec<(&str, u64, bool)> = would
        .iter()
        .map(|(name, r)| (*name, r.rows, r.more))
        .collect();
    assert_eq!(
        rows,
        vec![
            ("idempotency-keys", 20, true),
            ("outbox-delivered", 20, true),
            ("outbox-dead", 5, false),
            ("outbox-secrets", 13, false),
            ("webhook-deliveries", 12, false),
            ("form-answers", 12, false),
        ],
        "it counts what a real run could do, capped like one"
    );
}

async fn a_second_runner_is_kept_out_while_one_runs(server: &TempPostgres) {
    let pool = seeded(server).await;
    exec(&pool, "create function slow_delete() returns trigger language plpgsql as $$ begin perform pg_sleep(0.4); return old; end $$").await;
    exec(&pool, "create trigger slow before delete on idempotency_key for each row execute function slow_delete()").await;
    let (first, _) = scheduler(&pool, settings(1, 1, false));
    let first = Arc::new(first);
    let other = server
        .owner_pool(pool.connect_options().get_database().unwrap())
        .await
        .unwrap();
    let (second, second_metrics) = scheduler(&other, settings(1000, 50, false));

    let running = {
        let first = Arc::clone(&first);
        tokio::spawn(async move { run(&first, "idempotency-keys").await })
    };
    while n(
        &pool,
        "select count(*) from pg_locks where locktype = 'advisory' and granted",
    )
    .await
        == 0
    {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(run(&second, "idempotency-keys").await, Outcome::Skipped);
    assert_eq!(
        n(
            &pool,
            "select count(*) from idempotency_key where key like 'old-%'"
        )
        .await,
        25,
        "the runner that was kept out removed nothing"
    );
    assert_eq!(
        report(run(&second, "form-answers").await).rows,
        12,
        "another task is not kept out"
    );
    let done = report(running.await.unwrap());
    assert_eq!(done.rows, 1);
    assert!(
        second_metrics
            .render()
            .contains(r#"maintenance_runs_total{task="idempotency-keys",outcome="skipped"} 1"#)
    );
    exec(&pool, "drop trigger slow on idempotency_key").await;
    assert_eq!(
        report(run(&second, "idempotency-keys").await).rows,
        24,
        "free again once it is over"
    );
}

async fn the_scheduler_runs_every_task_reports_and_stops(server: &TempPostgres) {
    let pool = seeded(server).await;
    exec(
        &pool,
        "alter table form_response rename to form_answers_moved",
    )
    .await;
    let (scheduler, metrics) = scheduler(&pool, settings(1000, 50, false));
    let (stop, signal) = watch::channel(false);
    let looping = tokio::spawn(async move { scheduler.run(signal).await });
    tokio::time::timeout(Duration::from_secs(20), async {
        while n(&pool, "select count(*) from idempotency_key").await > 5
            || n(&pool, "select count(*) from integration_delivery").await > 2
        {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .expect("every task ran at start-up");
    stop.send(true).unwrap();
    tokio::time::timeout(Duration::from_secs(10), looping)
        .await
        .expect("it stops when told to")
        .unwrap();
    let text = metrics.render();
    assert!(
        text.contains(r#"maintenance_rows_total{task="idempotency-keys"} 25"#),
        "{text}"
    );
    assert!(text.contains(r#"maintenance_runs_total{task="idempotency-keys",outcome="ran"} 1"#));
    assert!(
        text.contains(r#"maintenance_runs_total{task="form-answers",outcome="failed"} 1"#),
        "a task that cannot run is counted as failed and the others carry on"
    );
    assert!(text.contains(r#"maintenance_backlog{task="idempotency-keys"} 0"#));
    assert!(
        text.contains(r#"maintenance_last_success_timestamp_seconds{task="idempotency-keys"}"#)
    );
    assert!(!text.contains("last_success_timestamp_seconds{task=\"form-answers\"}"));
}

async fn a_key_is_kept_for_the_days_the_column_says(server: &TempPostgres) {
    let db = server.fresh_database().await.unwrap();
    let pool = server.owner_pool(&db).await.unwrap();
    exec(
        &pool,
        "insert into \"user\" (id, name, email) values ('u', 'T', 'u@example.test')",
    )
    .await;
    exec(
        &pool,
        "insert into workspace (id, user_id, name) values ('w', 'u', 'W')",
    )
    .await;
    exec(&pool, "insert into idempotency_key (workspace_id, operation, key, payload_hash, resource_type, resource_id)
                 values ('w', 'op', 'just-made', 'h', 'thing', 'r')").await;
    let days: i64 = n(
        &pool,
        "select extract(day from expires_at - created_at)::bigint from idempotency_key",
    )
    .await;
    assert_eq!(days, i64::from(IDEMPOTENCY_KEEP_DAYS));
    let (scheduler, _) = scheduler(&pool, settings(100, 5, false));
    assert_eq!(report(run(&scheduler, "idempotency-keys").await).rows, 0);
    exec(&pool, "update idempotency_key set expires_at = now() - interval '1 day', created_at = now() - interval '31 days'").await;
    assert_eq!(report(run(&scheduler, "idempotency-keys").await).rows, 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn maintenance() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    each_task_forgets_what_is_due_and_only_that(&server).await;
    tokens_are_removed_from_old_events_and_nothing_else(&server).await;
    a_run_is_bounded_and_the_backlog_is_worked_off_over_several(&server).await;
    a_dry_run_counts_and_deletes_nothing(&server).await;
    a_second_runner_is_kept_out_while_one_runs(&server).await;
    the_scheduler_runs_every_task_reports_and_stops(&server).await;
    a_key_is_kept_for_the_days_the_column_says(&server).await;
}
