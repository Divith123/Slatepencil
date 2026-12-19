//! Database-backed proof of the outbox and of tenant isolation, on a private throwaway PostgreSQL.
//!
//! One `#[tokio::test]` drives named cases against fresh copies of the migrated template, so the
//! cluster is started once and always stopped. Needs the PostgreSQL binaries: put them on `PATH` or
//! set `SLATEPENCIL_PG_BIN` (for example `/opt/homebrew/opt/postgresql@18/bin`).

#![cfg(feature = "testing")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use std::time::Duration;

use persistence::{
    outbox::{self, ClaimPlan, Failed, NewEvent},
    tenant::TenantTx,
    testing::TempPostgres,
};
use serde_json::json;
use sqlx::{PgPool, postgres::PgPoolOptions};

async fn seed_workspace(owner: &PgPool, id: &str) {
    let user = format!("u-{id}");
    sqlx::query("insert into \"user\" (id, name, email) values ($1, 'Tester', $2)")
        .bind(&user)
        .bind(format!("{user}@example.test"))
        .execute(owner)
        .await
        .unwrap();
    sqlx::query("insert into workspace (id, user_id, name) values ($1, $2, $3)")
        .bind(id)
        .bind(&user)
        .bind(format!("Synthetic {id}"))
        .execute(owner)
        .await
        .unwrap();
}

async fn event(owner: &PgPool, workspace: &str, n: i32) -> uuid::Uuid {
    let mut conn = owner.acquire().await.unwrap();
    outbox::enqueue(
        &mut conn,
        &NewEvent {
            workspace_id: workspace,
            topic: "payment.recorded",
            aggregate_type: "payment",
            aggregate_id: &format!("p{n}"),
            payload: &json!({"n": n}),
        },
    )
    .await
    .unwrap()
}

async fn the_announcement_exists_exactly_when_the_change_does(server: &TempPostgres) {
    let db = server.fresh_database().await.unwrap();
    let owner = server.owner_pool(&db).await.unwrap();
    seed_workspace(&owner, "w-aaaaaaaa").await;
    let mut tx = owner.begin().await.unwrap();
    outbox::enqueue(
        &mut tx,
        &NewEvent {
            workspace_id: "w-aaaaaaaa",
            topic: "t",
            aggregate_type: "a",
            aggregate_id: "1",
            payload: &json!({}),
        },
    )
    .await
    .unwrap();
    tx.rollback().await.unwrap();
    let rolled_back: i64 = sqlx::query_scalar("select count(*) from outbox_event")
        .fetch_one(&owner)
        .await
        .unwrap();
    assert_eq!(
        rolled_back, 0,
        "a rolled-back change leaves no announcement"
    );
    event(&owner, "w-aaaaaaaa", 1).await;
    let committed: i64 = sqlx::query_scalar("select count(*) from outbox_event")
        .fetch_one(&owner)
        .await
        .unwrap();
    assert_eq!(committed, 1);
}

async fn a_lease_can_be_lost_and_a_stale_fence_changes_nothing(server: &TempPostgres) {
    let db = server.fresh_database().await.unwrap();
    let owner = server.owner_pool(&db).await.unwrap();
    seed_workspace(&owner, "w-aaaaaaaa").await;
    let id = event(&owner, "w-aaaaaaaa", 1).await;
    let first = outbox::claim(&owner, "worker-1", ClaimPlan::oldest(10, 0.2))
        .await
        .unwrap();
    assert_eq!(first.len(), 1);
    assert_eq!((first[0].attempts, first[0].fence), (1, 1));
    assert!(
        outbox::claim(&owner, "worker-2", ClaimPlan::oldest(10, 30.0))
            .await
            .unwrap()
            .is_empty(),
        "a live lease is not taken"
    );

    tokio::time::sleep(Duration::from_millis(300)).await; // worker-1 is too slow: its lease lapses
    let second = outbox::claim(&owner, "worker-2", ClaimPlan::oldest(10, 30.0))
        .await
        .unwrap();
    assert_eq!(second.len(), 1);
    assert_eq!((second[0].attempts, second[0].fence), (2, 2));

    assert!(
        !outbox::ack(&owner, id, first[0].fence).await.unwrap(),
        "the slow worker cannot acknowledge"
    );
    assert_eq!(
        outbox::fail(&owner, id, first[0].fence, "late", 5, 1.0, 60.0)
            .await
            .unwrap(),
        Failed::LeaseLost
    );
    assert!(outbox::ack(&owner, id, second[0].fence).await.unwrap());
    assert!(
        !outbox::ack(&owner, id, second[0].fence).await.unwrap(),
        "done is done"
    );
    assert!(
        outbox::claim(&owner, "worker-3", ClaimPlan::oldest(10, 30.0))
            .await
            .unwrap()
            .is_empty()
    );
}

async fn failures_retry_with_backoff_then_become_dead_letters(server: &TempPostgres) {
    let db = server.fresh_database().await.unwrap();
    let owner = server.owner_pool(&db).await.unwrap();
    seed_workspace(&owner, "w-aaaaaaaa").await;
    let id = event(&owner, "w-aaaaaaaa", 1).await;
    let mut outcomes = Vec::new();
    for _ in 0..3 {
        sqlx::query("update outbox_event set available_at = now() where id = $1")
            .bind(id)
            .execute(&owner)
            .await
            .unwrap();
        let leased = outbox::claim(&owner, "w", ClaimPlan::oldest(1, 30.0))
            .await
            .unwrap();
        outcomes.push(
            outbox::fail(&owner, id, leased[0].fence, "boom", 3, 0.5, 5.0)
                .await
                .unwrap(),
        );
    }
    assert_eq!(outcomes, [Failed::Retry, Failed::Retry, Failed::Dead]);
    let (dead, error): (bool, String) =
        sqlx::query_as("select dead_at is not null, last_error from outbox_event where id = $1")
            .bind(id)
            .fetch_one(&owner)
            .await
            .unwrap();
    assert!(dead);
    assert_eq!(error, "boom");
    sqlx::query("update outbox_event set available_at = now()")
        .execute(&owner)
        .await
        .unwrap();
    assert!(
        outbox::claim(&owner, "w", ClaimPlan::oldest(1, 30.0))
            .await
            .unwrap()
            .is_empty(),
        "a dead letter is never leased again"
    );
}

async fn racing_workers_lease_disjoint_sets(server: &TempPostgres) {
    let db = server.fresh_database().await.unwrap();
    let owner = server.owner_pool(&db).await.unwrap();
    seed_workspace(&owner, "w-aaaaaaaa").await;
    for n in 0..200 {
        event(&owner, "w-aaaaaaaa", n).await;
    }
    let mut handles = Vec::new();
    for w in 0..4 {
        let pool = owner.clone();
        handles.push(tokio::spawn(async move {
            let mut mine = Vec::new();
            loop {
                let got = outbox::claim(&pool, &format!("w{w}"), ClaimPlan::oldest(7, 30.0))
                    .await
                    .unwrap();
                if got.is_empty() {
                    return mine;
                }
                for row in got {
                    assert!(outbox::ack(&pool, row.id, row.fence).await.unwrap());
                    mine.push(row.id);
                }
            }
        }));
    }
    let mut all = Vec::new();
    for h in handles {
        all.extend(h.await.unwrap());
    }
    let unique: std::collections::HashSet<_> = all.iter().collect();
    assert_eq!(
        (all.len(), unique.len()),
        (200, 200),
        "every row is processed exactly once"
    );
}

async fn the_application_role_sees_only_its_own_workspace(server: &TempPostgres) {
    let db = server.fresh_database().await.unwrap();
    let owner = server.owner_pool(&db).await.unwrap();
    for ws in ["w-aaaaaaaa", "w-bbbbbbbb"] {
        seed_workspace(&owner, ws).await;
        sqlx::query("insert into school_class (id, workspace_id, name) values ($1, $2, 'Class 5')")
            .bind(format!("c-{ws}"))
            .bind(ws)
            .execute(&owner)
            .await
            .unwrap();
        event(&owner, ws, 1).await;
    }
    let app: PgPool = PgPoolOptions::new()
        .max_connections(1)
        .connect(&server.app_url(&db))
        .await
        .unwrap();

    let unbound: i64 = sqlx::query_scalar("select count(*) from school_class")
        .fetch_one(&app)
        .await
        .unwrap();
    assert_eq!(
        unbound, 0,
        "no workspace bound: nothing is visible (fail closed)"
    );

    let mut a = TenantTx::begin(&app, "w-aaaaaaaa").await.unwrap();
    let seen: Vec<String> = sqlx::query_scalar("select workspace_id from school_class")
        .fetch_all(a.conn())
        .await
        .unwrap();
    assert_eq!(seen, ["w-aaaaaaaa"]);
    let seen_events: i64 = sqlx::query_scalar("select count(*) from outbox_event")
        .fetch_one(a.conn())
        .await
        .unwrap();
    assert_eq!(seen_events, 1);
    let stolen =
        sqlx::query("update school_class set name = 'Hacked' where workspace_id = 'w-bbbbbbbb'")
            .execute(a.conn())
            .await
            .unwrap();
    assert_eq!(
        stolen.rows_affected(),
        0,
        "another workspace's rows cannot even be addressed"
    );
    a.commit().await.unwrap();

    // A statement that fails aborts its transaction; dropping it rolls back, binding included.
    let mut b = TenantTx::begin(&app, "w-aaaaaaaa").await.unwrap();
    let planted = sqlx::query(
        "insert into school_class (id, workspace_id, name) values ('x', 'w-bbbbbbbb', 'Planted')",
    )
    .execute(b.conn())
    .await;
    assert!(
        planted.is_err(),
        "WITH CHECK refuses a row for another workspace"
    );
    drop(b);

    // The binding dies with the transaction: the next user of the pooled connection starts clean.
    let after: i64 = sqlx::query_scalar("select count(*) from school_class")
        .fetch_one(&app)
        .await
        .unwrap();
    assert_eq!(
        after, 0,
        "a pooled connection does not remember the previous workspace"
    );
    let leaked: Option<String> =
        sqlx::query_scalar("select current_setting('app.workspace_id', true)")
            .fetch_one(&app)
            .await
            .unwrap();
    assert!(
        leaked.as_deref().is_none_or(str::is_empty),
        "the binding did not outlive its transaction: {leaked:?}"
    );
    let hacked: i64 =
        sqlx::query_scalar("select count(*) from school_class where name = 'Hacked' or id = 'x'")
            .fetch_one(&owner)
            .await
            .unwrap();
    assert_eq!(hacked, 0);
}

async fn connect_ping_and_migrate_work_and_migrating_twice_is_harmless(server: &TempPostgres) {
    let name = server.fresh_database().await.unwrap();
    let pool = persistence::connect(&server.url(&name), 2).await.unwrap();
    assert!(persistence::ping(&pool).await);
    persistence::migrate(&pool).await.unwrap();
    persistence::migrate(&pool).await.unwrap();
    let applied: i64 = sqlx::query_scalar("select count(*) from _sqlx_migrations where success")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        applied,
        i64::try_from(persistence::MIGRATOR.migrations.len()).unwrap()
    );
    pool.close().await;
    assert!(
        !persistence::ping(&pool).await,
        "a closed pool does not answer"
    );
    assert!(
        persistence::connect("postgres://nobody@127.0.0.1:1/none?sslmode=disable", 1)
            .await
            .is_err()
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn outbox_and_tenant_isolation() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    connect_ping_and_migrate_work_and_migrating_twice_is_harmless(&server).await;
    the_announcement_exists_exactly_when_the_change_does(&server).await;
    a_lease_can_be_lost_and_a_stale_fence_changes_nothing(&server).await;
    failures_retry_with_backoff_then_become_dead_letters(&server).await;
    racing_workers_lease_disjoint_sets(&server).await;
    the_application_role_sees_only_its_own_workspace(&server).await;
}
