//! What a handler writes on the event it holds: fenced, atomic, and gone with the lease.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::too_many_lines
)]

use jobs::checkpoint::{Change, apply, holds};
use persistence::{
    outbox::{self, ClaimPlan, Leased},
    testing::TempPostgres,
};
use serde_json::{Value, json};
use sqlx::PgPool;

async fn event(server: &TempPostgres, payload: &Value) -> (PgPool, Leased) {
    let db = server.fresh_database().await.unwrap();
    let owner = server.owner_pool(&db).await.unwrap();
    sqlx::query("insert into \"user\" (id, name, email) values ('u', 'T', 'u@example.test')")
        .execute(&owner)
        .await
        .unwrap();
    sqlx::query("insert into workspace (id, user_id, name) values ('w', 'u', 'W')")
        .execute(&owner)
        .await
        .unwrap();
    sqlx::query(
        "insert into outbox_event (workspace_id, topic, aggregate_type, aggregate_id, payload)
         values ('w', 't', 'thing', 'x', $1)",
    )
    .bind(payload)
    .execute(&owner)
    .await
    .unwrap();
    let mut rows = outbox::claim(&owner, "me", ClaimPlan::oldest(1, 30.0))
        .await
        .unwrap();
    (owner, rows.remove(0))
}

async fn payload(owner: &PgPool) -> Value {
    sqlx::query_scalar("select payload from outbox_event")
        .fetch_one(owner)
        .await
        .unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn checkpoints() {
    let server = TempPostgres::start().await.unwrap();

    // Served receivers accumulate, in order, and a secret is removed in the same statement.
    let (owner, held) = event(
        &server,
        &json!({"token": "SECRET-TOKEN", "email": "a@b.test"}),
    )
    .await;
    let written = Change {
        append: Some(("mailed", "one")),
        remove: &["token"],
    };
    assert!(apply(&owner, &held, &written).await.unwrap());
    let after = payload(&owner).await;
    assert_eq!(after, json!({"email": "a@b.test", "mailed": ["one"]}));
    assert!(!after.to_string().contains("SECRET-TOKEN"));
    assert!(holds(&after, "mailed", "one"));
    assert!(!holds(&after, "mailed", "two"));

    let second = Change {
        append: Some(("mailed", "two")),
        remove: &[],
    };
    assert!(apply(&owner, &held, &second).await.unwrap());
    assert_eq!(payload(&owner).await["mailed"], json!(["one", "two"]));

    // Removing a key that is not there, with nothing to add, is not an error.
    let nothing = Change {
        append: None,
        remove: &["token", "never-there"],
    };
    assert!(apply(&owner, &held, &nothing).await.unwrap());
    assert_eq!(payload(&owner).await["mailed"], json!(["one", "two"]));

    // Once the lease moved on the former holder changes nothing: its secret stays, its note is lost.
    let (owner, stale) = event(&server, &json!({"token": "SECRET-TOKEN"})).await;
    sqlx::query("update outbox_event set lease_expires_at = now() - interval '1 second'")
        .execute(&owner)
        .await
        .unwrap();
    let newer = outbox::claim(&owner, "other", ClaimPlan::oldest(1, 30.0))
        .await
        .unwrap()
        .remove(0);
    assert!(newer.fence > stale.fence);
    assert!(!apply(&owner, &stale, &written).await.unwrap());
    assert_eq!(payload(&owner).await, json!({"token": "SECRET-TOKEN"}));
    assert!(apply(&owner, &newer, &written).await.unwrap());
    assert_eq!(payload(&owner).await, json!({"mailed": ["one"]}));

    // A finished event is not touched.
    assert!(outbox::ack(&owner, newer.id, newer.fence).await.unwrap());
    assert!(!apply(&owner, &newer, &second).await.unwrap());
    assert_eq!(payload(&owner).await, json!({"mailed": ["one"]}));
}
