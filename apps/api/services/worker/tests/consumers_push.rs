//! `push.requested`: one opaque hint to each live token of the people named, and only of people who
//! are still members of the event's institution.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

mod support;

use std::{sync::Arc, time::Duration};

use integration::push::{FakePush, Platform};
use jobs::{Settings, Worker};
use persistence::testing::TempPostgres;
use serde_json::json;
use support::World;
use worker::consumers::notify::push::PushHints;

async fn token(w: &World, ws: &str, user: &str, install: &str, platform: &str, token: &str) {
    w.exec(&format!(
        "insert into push_token (workspace_id, subject_id, installation_id, platform, token)
         values ('{ws}', '{user}', '{install}', '{platform}', '{token}')"
    ))
    .await;
}

fn worker(w: &World, provider: Arc<FakePush>) -> Worker {
    let mut settings = Settings::new("test-worker");
    settings.lease = Duration::from_secs(20);
    settings.max_attempts = 3;
    // The test reads `available_at > now()` after the worker returns; keep the retry clearly in
    // the future instead of racing a 5 ms jittered delay.
    settings.backoff_base = Duration::from_secs(5);
    settings.backoff_cap = Duration::from_secs(10);
    Worker::new(
        w.pool.clone(),
        vec![Arc::new(PushHints::new(w.pool.clone(), provider))],
        settings,
    )
}

#[tokio::test]
async fn hints_go_to_current_members_only_and_dead_tokens_are_forgotten() {
    let server = TempPostgres::start().await.unwrap();
    let w = World::new(&server, 3).await;
    w.user("u-gone", "g@example.test").await;
    w.member("w-a", "teacher", "t@example.test", "teacher")
        .await;
    // u-gone never was a member of w-a, yet holds a token row there (a membership that ended).
    token(&w, "w-a", "u-teacher", "install-aaaa-1", "fcm", "tok-live").await;
    token(&w, "w-a", "u-teacher", "install-aaaa-2", "apns", "tok-dead").await;
    token(&w, "w-a", "u-gone", "install-aaaa-3", "fcm", "tok-left").await;

    let provider = Arc::new(FakePush {
        invalid: vec!["tok-dead".to_owned()],
        ..FakePush::default()
    });
    w.announce(
        "w-a",
        "push.requested",
        &json!({"userIds": ["u-teacher", "u-gone"], "kind": "sync", "ids": ["notice-1"]}),
    )
    .await;
    assert_eq!(worker(&w, provider.clone()).run_once().await.unwrap(), 1);

    let sent = provider.sent.lock().unwrap().clone();
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!((sent[0].0, sent[0].1.as_str()), (Platform::Fcm, "tok-live"));
    assert_eq!(sent[0].2.ids, ["notice-1"]);
    assert_eq!(
        w.count("select count(*) from push_token where revoked_at is not null")
            .await,
        1
    );
    assert_eq!(
        w.count(
            "select count(*) from push_token where token = 'tok-dead' and revoked_at is not null"
        )
        .await,
        1
    );
}

#[tokio::test]
async fn a_provider_that_is_down_is_tried_again() {
    let server = TempPostgres::start().await.unwrap();
    let w = World::new(&server, 3).await;
    w.member("w-a", "teacher", "t@example.test", "teacher")
        .await;
    token(&w, "w-a", "u-teacher", "install-aaaa-1", "fcm", "tok-live").await;
    let id = w
        .announce(
            "w-a",
            "push.requested",
            &json!({"userIds": ["u-teacher"], "kind": "sync"}),
        )
        .await;
    let provider = Arc::new(FakePush {
        down: true,
        ..FakePush::default()
    });
    worker(&w, provider).run_once().await.unwrap();
    let row = w.row(id).await;
    assert!(
        !row.delivered && row.waiting_for_a_retry,
        "a transient failure waits for another turn"
    );
}
