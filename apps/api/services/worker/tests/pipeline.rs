//! From a request to a receiver: a payment is taken through the real API, the worker announces it,
//! and a signed webhook arrives. Nothing in between is faked: the router, the SQL, the outbox, the
//! worker's handlers, the sender and a receiver listening on this machine.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[path = "../../api/tests/support/mod.rs"]
mod support;

use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::{
    Router,
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode},
    routing::post,
};
use domain_operations::webhooks::{secret_box::seal_with_nonce, signing::verifies};
use integration::{
    mail::LogMailer,
    webhooks::{Sender, run_due},
};
use jobs::{Settings, Worker};
use observability::Secret;
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::SECRET;
use worker::{
    consumers::{self, Deps},
    handlers::FanOut,
    metrics::Metrics,
    storage::NoBucket,
};

const SIGNING: &str = "whsec_MfKQ9r8GKYqrTwjUPD8ILPZIo2LaLaSw";

type Seen = Arc<Mutex<Vec<(HeaderMap, String)>>>;

async fn take(State(seen): State<Seen>, headers: HeaderMap, body: Bytes) -> StatusCode {
    seen.lock()
        .unwrap()
        .push((headers, String::from_utf8_lossy(&body).into_owned()));
    StatusCode::NO_CONTENT
}

async fn receiver() -> (Seen, u16) {
    let seen: Seen = Arc::default();
    let app = Router::new()
        .route("/hook", post(take))
        .with_state(seen.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (seen, port)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_payment_becomes_a_signed_webhook() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    let world = support::World::new(&server).await;
    let (founder, _) = world.person("founder").await;
    world.workspace("w-a", &founder).await;
    let (_, accountant) = world.staff_member("w-a", "accountant", "accountant").await;
    let student = world.student("w-a", 1).await;
    world
        .charge("w-a", &student, 1, "Tuition", 5000, "2026-01-10")
        .await;
    let (seen, port) = receiver().await;
    let sealed = seal_with_nonce(SIGNING, SECRET, &[5; 12]).unwrap();
    sqlx::query("insert into integration_webhook (id, workspace_id, name, url, events, secret, secret_hint) values ('h1', 'w-a', 'Accounts', $1, '[\"payment.recorded\"]', $2, 'LaSw')")
        .bind(format!("http://127.0.0.1:{port}/hook"))
        .bind(sealed)
        .execute(&world.owner)
        .await
        .unwrap();

    let paid = world
        .post(
            "/v1/fees/payments",
            &accountant,
            &json!({"studentId": student, "amount": 3000, "method": "cash"}),
        )
        .await;
    assert_eq!(paid.status, StatusCode::CREATED, "{}", paid.body);
    let payment_id = paid.body["receipt"]["id"].as_str().unwrap().to_owned();

    // The request returned before anything was sent: all that exists is the announcement.
    assert_eq!(seen.lock().unwrap().len(), 0);
    assert_eq!(world.count("select count(*) from outbox_event where topic = 'payment.recorded' and delivered_at is null").await, 1);
    assert_eq!(
        world
            .count("select count(*) from integration_delivery")
            .await,
        0
    );

    let mut settings = Settings::new("test-worker");
    settings.lease = Duration::from_secs(30);
    let deps = Arc::new(Deps {
        pool: world.owner.clone(),
        mailer: Arc::new(LogMailer),
        objects: Arc::new(NoBucket),
        web_url: "https://app.example.test".to_owned(),
        seal_secret: Secret::new(SECRET.to_owned()),
        max_attempts: settings.max_attempts,
        metrics: Arc::new(Metrics::new()),
        year: consumers::current_year,
    });
    let mut handlers = consumers::all(&deps);
    handlers.push(Arc::new(FanOut::new(world.owner.clone())));
    let outbox = Worker::new(world.owner.clone(), handlers, settings);
    // The payment and the journal it posted: two announcements, both finished.
    assert_eq!(outbox.run_once().await.unwrap(), 2);
    assert_eq!(
        world
            .count("select count(*) from outbox_event where delivered_at is not null")
            .await,
        2
    );
    assert_eq!(
        world
            .count("select count(*) from integration_delivery where status = 'pending'")
            .await,
        1
    );

    assert_eq!(
        run_due(&world.owner, &Sender::new(true).unwrap(), SECRET, 25)
            .await
            .unwrap(),
        1
    );
    let (headers, body) = {
        let hits = seen.lock().unwrap();
        assert_eq!(hits.len(), 1);
        hits[0].clone()
    };
    let (headers, body) = (&headers, &body);
    let id = headers["webhook-id"].to_str().unwrap();
    let timestamp: i64 = headers["webhook-timestamp"]
        .to_str()
        .unwrap()
        .parse()
        .unwrap();
    assert!(verifies(
        SIGNING,
        headers["webhook-signature"].to_str().unwrap(),
        id,
        timestamp,
        body
    ));
    let sent: Value = serde_json::from_str(body).unwrap();
    assert_eq!(sent["type"], "payment.recorded");
    assert_eq!(
        (
            sent["data"]["paymentId"].clone(),
            sent["data"]["amount"].clone(),
            sent["data"]["currency"].clone()
        ),
        (json!(payment_id), json!(3000), json!("USD"))
    );
    assert!(
        sent["data"].get("studentName").is_none(),
        "an event holds ids and little else"
    );
    assert_eq!(
        world
            .count("select count(*) from integration_delivery where status = 'delivered'")
            .await,
        1
    );

    // Running the worker again, or the announcement being handled twice, sends nothing more.
    sqlx::query(
        "update outbox_event set delivered_at = null, leased_by = null, lease_expires_at = null",
    )
    .execute(&world.owner)
    .await
    .unwrap();
    outbox.run_once().await.unwrap();
    assert_eq!(
        run_due(&world.owner, &Sender::new(true).unwrap(), SECRET, 25)
            .await
            .unwrap(),
        0
    );
    assert_eq!(seen.lock().unwrap().len(), 1);
}
