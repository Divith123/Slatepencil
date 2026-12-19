//! Webhook delivery end to end: a real receiver on this machine, a private PostgreSQL, the real
//! sender. What a receiver sees is checked as a receiver would check it (the Standard Webhooks
//! signature, the id, the timestamp), and what is stored is checked in the tables.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::{
    Router,
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    routing::post,
};
use domain_operations::webhooks::{secret_box::seal_with_nonce, signing::verifies};
use integration::webhooks::{PAUSED_TOPIC, Sender, fan_out, purge, run_due};
use persistence::{outbox::Leased, testing::TempPostgres};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const SERVER_SECRET: &str = "a-server-secret-of-at-least-thirty-two-characters";
const SIGNING: &str = "whsec_MfKQ9r8GKYqrTwjUPD8ILPZIo2LaLaSw";
const OLD_SIGNING: &str = "whsec_Zm9ybWVyLXNlY3JldC1ieXRlcy0xMjM0NTY3ODkwMTI=";

/// What the receiver was asked, and what it will answer next.
#[derive(Default)]
struct Receiver {
    hits: Mutex<Vec<(HeaderMap, String)>>,
    script: Mutex<VecDeque<Step>>,
}

#[derive(Clone, Copy)]
struct Step {
    status: u16,
    delay_ms: u64,
    redirect: bool,
}

async fn receive(
    State(r): State<Arc<Receiver>>,
    headers: HeaderMap,
    body: Bytes,
) -> (StatusCode, HeaderMap) {
    r.hits
        .lock()
        .unwrap()
        .push((headers, String::from_utf8_lossy(&body).into_owned()));
    let step = r.script.lock().unwrap().pop_front().unwrap_or(Step {
        status: 200,
        delay_ms: 0,
        redirect: false,
    });
    if step.delay_ms > 0 {
        tokio::time::sleep(Duration::from_millis(step.delay_ms)).await;
    }
    let mut out = HeaderMap::new();
    if step.redirect {
        out.insert(header::LOCATION, "/elsewhere".parse().unwrap());
    }
    (StatusCode::from_u16(step.status).unwrap(), out)
}

async fn elsewhere(State(r): State<Arc<Receiver>>) -> StatusCode {
    r.hits
        .lock()
        .unwrap()
        .push((HeaderMap::new(), "ELSEWHERE".to_owned()));
    StatusCode::OK
}

async fn receiver() -> (Arc<Receiver>, u16) {
    let state = Arc::new(Receiver::default());
    let app = Router::new()
        .route("/hook", post(receive))
        .route("/elsewhere", post(elsewhere).get(elsewhere))
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (state, port)
}

fn script(r: &Receiver, steps: &[(u16, u64)]) {
    *r.script.lock().unwrap() = steps
        .iter()
        .map(|(status, delay_ms)| Step {
            status: *status,
            delay_ms: *delay_ms,
            redirect: false,
        })
        .collect();
}

async fn database(server: &TempPostgres) -> PgPool {
    let db = server.fresh_database().await.unwrap();
    let owner = server.owner_pool(&db).await.unwrap();
    for id in ["w-a", "w-b"] {
        sqlx::query("insert into \"user\" (id, name, email) values ($1, 'T', $2)")
            .bind(format!("u-{id}"))
            .bind(format!("{id}@example.test"))
            .execute(&owner)
            .await
            .unwrap();
        sqlx::query("insert into workspace (id, user_id, name) values ($1, $2, 'W')")
            .bind(id)
            .bind(format!("u-{id}"))
            .execute(&owner)
            .await
            .unwrap();
    }
    owner
}

async fn hook(owner: &PgPool, workspace: &str, id: &str, url: &str, events: &Value, status: &str) {
    let sealed = seal_with_nonce(SIGNING, SERVER_SECRET, &[9; 12]).unwrap();
    sqlx::query(
        "insert into integration_webhook (id, workspace_id, name, url, events, status, secret, secret_hint)
         values ($1, $2, $3, $4, $5, $6, $7, 'LaSw')",
    )
    .bind(id).bind(workspace).bind(format!("Hook {id}")).bind(url).bind(events).bind(status).bind(sealed)
    .execute(owner).await.unwrap();
}

fn event(workspace: &str, topic: &str) -> Leased {
    Leased {
        id: Uuid::new_v4(),
        workspace_id: workspace.to_owned(),
        topic: topic.to_owned(),
        aggregate_type: "fee_payment".to_owned(),
        aggregate_id: "p1".to_owned(),
        payload: json!({"paymentId": "p1", "amount": 1500}),
        attempts: 1,
        fence: 1,
        created_at: sqlx::types::time::OffsetDateTime::now_utc(),
    }
}

async fn one<
    T: for<'r> sqlx::Decode<'r, sqlx::Postgres> + sqlx::Type<sqlx::Postgres> + Send + Unpin,
>(
    owner: &PgPool,
    sql: &'static str,
) -> T {
    sqlx::query_scalar(sql).fetch_one(owner).await.unwrap()
}

async fn make_due(owner: &PgPool) {
    sqlx::query("update integration_delivery set next_attempt_at = (now() at time zone 'utc') - interval '1 second' where status = 'pending'").execute(owner).await.unwrap();
}

fn sender() -> Sender {
    Sender::new(true).unwrap()
}

async fn fan_out_reaches_exactly_the_endpoints_that_asked(server: &TempPostgres) {
    let owner = database(server).await;
    let url = "http://127.0.0.1:9/hook";
    hook(
        &owner,
        "w-a",
        "h-subscribed",
        url,
        &json!(["payment.recorded", "student.created"]),
        "active",
    )
    .await;
    hook(
        &owner,
        "w-a",
        "h-other-topic",
        url,
        &json!(["student.created"]),
        "active",
    )
    .await;
    hook(
        &owner,
        "w-a",
        "h-paused",
        url,
        &json!(["payment.recorded"]),
        "attention",
    )
    .await;
    hook(
        &owner,
        "w-b",
        "h-elsewhere",
        url,
        &json!(["payment.recorded"]),
        "active",
    )
    .await;

    let announced = event("w-a", "payment.recorded");
    assert_eq!(fan_out(&owner, &announced).await.unwrap(), 1);
    let (hook_id, event_id, kind, payload): (String, String, String, Value) =
        sqlx::query_as("select webhook_id, event_id, type, payload from integration_delivery")
            .fetch_one(&owner)
            .await
            .unwrap();
    assert_eq!(
        (hook_id.as_str(), kind.as_str()),
        ("h-subscribed", "payment.recorded")
    );
    assert_eq!(event_id, format!("evt_{}", announced.id));
    assert_eq!(payload["type"], "payment.recorded");
    assert_eq!(payload["data"], json!({"paymentId": "p1", "amount": 1500}));
    let stamp = payload["timestamp"].as_str().unwrap();
    assert!(
        stamp.len() == 24 && stamp.ends_with('Z') && stamp.as_bytes()[10] == b'T',
        "{stamp}"
    );

    // Handled again and again (a restore, a retry), the same event adds nothing.
    for _ in 0..1000 {
        assert_eq!(fan_out(&owner, &announced).await.unwrap(), 0);
    }
    assert_eq!(
        one::<i64>(&owner, "select count(*) from integration_delivery").await,
        1
    );
    // A different event is a different delivery.
    assert_eq!(
        fan_out(&owner, &event("w-a", "payment.recorded"))
            .await
            .unwrap(),
        1
    );
    assert_eq!(
        fan_out(&owner, &event("w-a", "notice.published"))
            .await
            .unwrap(),
        0
    );
}

async fn a_delivery_is_signed_so_the_receiver_can_verify_it(server: &TempPostgres) {
    let owner = database(server).await;
    let (seen, port) = receiver().await;
    hook(
        &owner,
        "w-a",
        "h1",
        &format!("http://127.0.0.1:{port}/hook"),
        &json!(["payment.recorded"]),
        "active",
    )
    .await;
    let announced = event("w-a", "payment.recorded");
    fan_out(&owner, &announced).await.unwrap();
    assert_eq!(
        run_due(&owner, &sender(), SERVER_SECRET, 25).await.unwrap(),
        1
    );

    let (headers, body) = {
        let hits = seen.hits.lock().unwrap();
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
    assert_eq!(id, format!("evt_{}", announced.id));
    assert!(
        verifies(
            SIGNING,
            headers["webhook-signature"].to_str().unwrap(),
            id,
            timestamp,
            body
        ),
        "the receiver can verify the signature"
    );
    assert!(
        !verifies(
            SIGNING,
            headers["webhook-signature"].to_str().unwrap(),
            id,
            timestamp,
            &format!("{body} ")
        ),
        "and not of another body"
    );
    assert_eq!(headers["content-type"], "application/json");
    assert_eq!(headers["user-agent"], "Slatepencil-Webhooks/1");
    let sent: Value = serde_json::from_str(body).unwrap();
    assert_eq!(sent["data"]["amount"], 1500);

    let (status, attempts, response, error): (String, i32, Option<i32>, String) =
        sqlx::query_as("select status, attempts, response_status, error from integration_delivery")
            .fetch_one(&owner)
            .await
            .unwrap();
    assert_eq!(
        (status.as_str(), attempts, response, error.as_str()),
        ("delivered", 1, Some(200), "")
    );
    let log: Value = one(&owner, "select log from integration_delivery").await;
    assert_eq!(
        (log[0]["status"].clone(), log[0]["error"].clone()),
        (json!(200), json!(""))
    );
    assert_eq!(
        run_due(&owner, &sender(), SERVER_SECRET, 25).await.unwrap(),
        0,
        "a delivered event is not sent again"
    );
}

async fn a_rotated_secret_signs_beside_the_new_one_only_for_a_while(server: &TempPostgres) {
    let owner = database(server).await;
    let (seen, port) = receiver().await;
    hook(
        &owner,
        "w-a",
        "h1",
        &format!("http://127.0.0.1:{port}/hook"),
        &json!(["payment.recorded"]),
        "active",
    )
    .await;
    let old = seal_with_nonce(OLD_SIGNING, SERVER_SECRET, &[3; 12]).unwrap();
    sqlx::query("update integration_webhook set previous_secret = $1, previous_secret_until = (now() at time zone 'utc') + interval '1 hour'").bind(&old).execute(&owner).await.unwrap();
    fan_out(&owner, &event("w-a", "payment.recorded"))
        .await
        .unwrap();
    run_due(&owner, &sender(), SERVER_SECRET, 25).await.unwrap();
    {
        let hits = seen.hits.lock().unwrap();
        let header = hits[0].0["webhook-signature"].to_str().unwrap().to_owned();
        let (id, ts) = (
            hits[0].0["webhook-id"].to_str().unwrap(),
            hits[0].0["webhook-timestamp"]
                .to_str()
                .unwrap()
                .parse()
                .unwrap(),
        );
        assert_eq!(
            header.split(' ').count(),
            2,
            "two signatures while both secrets are in force"
        );
        assert!(
            verifies(SIGNING, &header, id, ts, &hits[0].1)
                && verifies(OLD_SIGNING, &header, id, ts, &hits[0].1)
        );
    }
    sqlx::query("update integration_webhook set previous_secret_until = (now() at time zone 'utc') - interval '1 minute'").execute(&owner).await.unwrap();
    fan_out(&owner, &event("w-a", "payment.recorded"))
        .await
        .unwrap();
    run_due(&owner, &sender(), SERVER_SECRET, 25).await.unwrap();
    let hits = seen.hits.lock().unwrap();
    assert_eq!(
        hits[1].0["webhook-signature"]
            .to_str()
            .unwrap()
            .split(' ')
            .count(),
        1,
        "the old secret stops signing when its grace ends"
    );
}

async fn failures_are_retried_with_growing_delays_then_given_up_on(server: &TempPostgres) {
    let owner = database(server).await;
    let (seen, port) = receiver().await;
    hook(
        &owner,
        "w-a",
        "h1",
        &format!("http://127.0.0.1:{port}/hook"),
        &json!(["payment.recorded"]),
        "active",
    )
    .await;
    script(&seen, &[(500, 0); 6]);
    fan_out(&owner, &event("w-a", "payment.recorded"))
        .await
        .unwrap();
    for (made, minutes) in [
        (1, Some(1)),
        (2, Some(5)),
        (3, Some(30)),
        (4, Some(120)),
        (5, Some(360)),
        (6, None),
    ] {
        make_due(&owner).await;
        assert_eq!(
            run_due(&owner, &sender(), SERVER_SECRET, 25).await.unwrap(),
            1,
            "attempt {made}"
        );
        let (status, wait): (String, Option<f64>) = sqlx::query_as("select status, extract(epoch from (next_attempt_at - (now() at time zone 'utc')))::float8 from integration_delivery").fetch_one(&owner).await.unwrap();
        match minutes {
            Some(m) => {
                assert_eq!(status, "pending");
                let wait = wait.unwrap();
                assert!(
                    (f64::from(m) * 60.0 - 5.0..=f64::from(m) * 60.0 + 1.0).contains(&wait),
                    "after attempt {made} the wait is {wait}s, expected {m} minutes"
                );
            }
            None => assert_eq!((status.as_str(), wait), ("failed", None)),
        }
    }
    let (attempts, error): (i32, String) =
        sqlx::query_as("select attempts, error from integration_delivery")
            .fetch_one(&owner)
            .await
            .unwrap();
    assert_eq!(
        (attempts, error.as_str()),
        (6, "The receiver answered 500.")
    );
    assert_eq!(
        one::<i64>(
            &owner,
            "select jsonb_array_length(log)::bigint from integration_delivery"
        )
        .await,
        6
    );
    assert_eq!(seen.hits.lock().unwrap().len(), 6);
    make_due(&owner).await;
    assert_eq!(
        run_due(&owner, &sender(), SERVER_SECRET, 25).await.unwrap(),
        0,
        "it is not tried a seventh time"
    );
}

async fn a_success_after_failures_clears_the_endpoints_count(server: &TempPostgres) {
    let owner = database(server).await;
    let (seen, port) = receiver().await;
    hook(
        &owner,
        "w-a",
        "h1",
        &format!("http://127.0.0.1:{port}/hook"),
        &json!(["payment.recorded"]),
        "active",
    )
    .await;
    script(&seen, &[(503, 0), (200, 0)]);
    fan_out(&owner, &event("w-a", "payment.recorded"))
        .await
        .unwrap();
    run_due(&owner, &sender(), SERVER_SECRET, 25).await.unwrap();
    assert_eq!(
        one::<i32>(
            &owner,
            "select consecutive_failures from integration_webhook"
        )
        .await,
        1
    );
    make_due(&owner).await;
    run_due(&owner, &sender(), SERVER_SECRET, 25).await.unwrap();
    assert_eq!(
        one::<i32>(
            &owner,
            "select consecutive_failures from integration_webhook"
        )
        .await,
        0
    );
    assert_eq!(
        one::<String>(&owner, "select status from integration_delivery").await,
        "delivered"
    );
}

async fn an_endpoint_that_says_it_is_gone_is_paused_and_its_owner_is_told(server: &TempPostgres) {
    let owner = database(server).await;
    let (seen, port) = receiver().await;
    hook(
        &owner,
        "w-a",
        "h1",
        &format!("http://127.0.0.1:{port}/hook"),
        &json!(["payment.recorded"]),
        "active",
    )
    .await;
    script(&seen, &[(410, 0)]);
    fan_out(&owner, &event("w-a", "payment.recorded"))
        .await
        .unwrap();
    fan_out(&owner, &event("w-a", "payment.recorded"))
        .await
        .unwrap();
    assert_eq!(
        run_due(&owner, &sender(), SERVER_SECRET, 25).await.unwrap(),
        2
    );
    assert_eq!(
        one::<String>(&owner, "select status from integration_webhook").await,
        "attention"
    );
    assert_eq!(
        one::<String>(&owner, "select paused_reason from integration_webhook").await,
        "The receiver answered that it is gone (410)."
    );
    let gone: i64 = one(
        &owner,
        "select count(*) from integration_delivery where status = 'failed' and attempts = 1",
    )
    .await;
    assert!(gone >= 1, "a 410 is not retried");
    let told: Vec<(String, Value)> = sqlx::query_as("select topic, payload from outbox_event")
        .fetch_all(&owner)
        .await
        .unwrap();
    assert_eq!(
        told.len(),
        1,
        "the owner is told once, however many deliveries were in flight"
    );
    assert_eq!(told[0].0, PAUSED_TOPIC);
    assert_eq!(told[0].1["webhookId"], "h1");
    // A paused endpoint receives nothing more.
    fan_out(&owner, &event("w-a", "payment.recorded"))
        .await
        .unwrap();
    make_due(&owner).await;
    assert_eq!(
        one::<i64>(&owner, "select count(*) from integration_delivery").await,
        2,
        "and no new delivery is made for it"
    );
}

async fn ten_failures_in_a_row_pause_the_endpoint(server: &TempPostgres) {
    let owner = database(server).await;
    let (seen, port) = receiver().await;
    hook(
        &owner,
        "w-a",
        "h1",
        &format!("http://127.0.0.1:{port}/hook"),
        &json!(["payment.recorded"]),
        "active",
    )
    .await;
    script(&seen, &[(500, 0); 30]);
    for _ in 0..12 {
        fan_out(&owner, &event("w-a", "payment.recorded"))
            .await
            .unwrap();
    }
    let sequential = Sender::new(true).unwrap();
    for _ in 0..12 {
        make_due(&owner).await;
        run_due(&owner, &sequential, SERVER_SECRET, 1)
            .await
            .unwrap();
    }
    assert_eq!(
        one::<String>(&owner, "select status from integration_webhook").await,
        "attention"
    );
    assert_eq!(
        one::<String>(&owner, "select paused_reason from integration_webhook").await,
        "The last 10 attempts all failed."
    );
    assert_eq!(
        one::<i64>(&owner, "select count(*) from outbox_event").await,
        1
    );
    let sent = seen.hits.lock().unwrap().len();
    assert_eq!(
        sent, 10,
        "nothing was sent after the tenth failure paused it"
    );
}

async fn the_address_guard_holds_at_the_moment_of_connecting(server: &TempPostgres) {
    let owner = database(server).await;
    let (seen, port) = receiver().await;
    let guarded = Sender::new(false).unwrap();
    for (n, address) in [
        format!("http://127.0.0.1:{port}/hook"),
        format!("http://[::1]:{port}/hook"),
        format!("http://localhost:{port}/hook"),
        format!("http://169.254.169.254:{port}/latest"),
        format!("http://2130706433:{port}/hook"),
    ]
    .into_iter()
    .enumerate()
    {
        let id = format!("h{n}");
        hook(
            &owner,
            "w-a",
            &id,
            &address,
            &json!(["payment.recorded"]),
            "active",
        )
        .await;
    }
    fan_out(&owner, &event("w-a", "payment.recorded"))
        .await
        .unwrap();
    run_due(&owner, &guarded, SERVER_SECRET, 25).await.unwrap();
    assert_eq!(
        seen.hits.lock().unwrap().len(),
        0,
        "nothing reached the private receiver, by address or by name"
    );
    let errors: Vec<String> = sqlx::query_scalar("select distinct error from integration_delivery")
        .fetch_all(&owner)
        .await
        .unwrap();
    assert!(
        errors.iter().all(|e| e
            == "That address points to a private network, which is not allowed."
            || e == "The receiver could not be reached."
            || e == "The address is not valid."),
        "{errors:?}"
    );
    assert!(
        errors
            .iter()
            .any(|e| e == "That address points to a private network, which is not allowed.")
    );
    for e in &errors {
        assert!(
            !e.contains("127.0.0.1") && !e.contains("169.254"),
            "an error names no address: {e}"
        );
    }
    // The same address works where private receivers are allowed (development).
    sqlx::query("update integration_delivery set next_attempt_at = (now() at time zone 'utc') - interval '1 second', status = 'pending', attempts = 0 where webhook_id = 'h0'").execute(&owner).await.unwrap();
    run_due(&owner, &sender(), SERVER_SECRET, 25).await.unwrap();
    assert_eq!(seen.hits.lock().unwrap().len(), 1);
}

async fn a_redirect_is_not_followed_and_nothing_the_receiver_says_is_kept(server: &TempPostgres) {
    let owner = database(server).await;
    let (seen, port) = receiver().await;
    hook(
        &owner,
        "w-a",
        "h1",
        &format!("http://127.0.0.1:{port}/hook"),
        &json!(["payment.recorded"]),
        "active",
    )
    .await;
    *seen.script.lock().unwrap() = VecDeque::from([Step {
        status: 302,
        delay_ms: 0,
        redirect: true,
    }]);
    fan_out(&owner, &event("w-a", "payment.recorded"))
        .await
        .unwrap();
    run_due(&owner, &sender(), SERVER_SECRET, 25).await.unwrap();
    let hits = seen.hits.lock().unwrap().clone();
    assert!(
        hits.iter().all(|(_, body)| body != "ELSEWHERE"),
        "the redirect target was never contacted"
    );
    assert_eq!(
        one::<String>(&owner, "select error from integration_delivery").await,
        "The receiver answered 302."
    );
}

async fn a_slow_unreachable_or_unknown_receiver_is_reported_in_plain_words(server: &TempPostgres) {
    let owner = database(server).await;
    let (seen, port) = receiver().await;
    let impatient = Sender::with_timeout(true, Duration::from_millis(300)).unwrap();
    hook(
        &owner,
        "w-a",
        "slow",
        &format!("http://127.0.0.1:{port}/hook"),
        &json!(["payment.recorded"]),
        "active",
    )
    .await;
    hook(
        &owner,
        "w-a",
        "closed",
        "http://127.0.0.1:1/hook",
        &json!(["payment.recorded"]),
        "active",
    )
    .await;
    hook(
        &owner,
        "w-a",
        "nowhere",
        "http://no-such-host.invalid/hook",
        &json!(["payment.recorded"]),
        "active",
    )
    .await;
    hook(
        &owner,
        "w-a",
        "garbage",
        "not a url",
        &json!(["payment.recorded"]),
        "active",
    )
    .await;
    script(&seen, &[(200, 2000)]);
    fan_out(&owner, &event("w-a", "payment.recorded"))
        .await
        .unwrap();
    run_due(&owner, &impatient, SERVER_SECRET, 25)
        .await
        .unwrap();
    let rows: Vec<(String, String)> =
        sqlx::query_as("select webhook_id, error from integration_delivery order by webhook_id")
            .fetch_all(&owner)
            .await
            .unwrap();
    let said = |id: &str| rows.iter().find(|(h, _)| h == id).unwrap().1.clone();
    assert!(said("slow").starts_with("No answer in"), "{}", said("slow"));
    assert_eq!(said("closed"), "The receiver refused the connection.");
    assert_eq!(said("nowhere"), "The address could not be found.");
    assert_eq!(said("garbage"), "The address is not valid.");
}

async fn a_secret_that_cannot_be_opened_fails_the_delivery_without_blaming_the_receiver(
    server: &TempPostgres,
) {
    let owner = database(server).await;
    let (seen, port) = receiver().await;
    hook(
        &owner,
        "w-a",
        "h1",
        &format!("http://127.0.0.1:{port}/hook"),
        &json!(["payment.recorded"]),
        "active",
    )
    .await;
    fan_out(&owner, &event("w-a", "payment.recorded"))
        .await
        .unwrap();
    run_due(
        &owner,
        &sender(),
        "another-server-secret-of-at-least-thirty-two",
        25,
    )
    .await
    .unwrap();
    assert_eq!(
        seen.hits.lock().unwrap().len(),
        0,
        "an unsigned delivery is never sent"
    );
    assert_eq!(
        one::<String>(&owner, "select error from integration_delivery").await,
        "The signing secret could not be read."
    );
    assert_eq!(
        one::<String>(&owner, "select status from integration_delivery").await,
        "failed"
    );
    assert_eq!(
        one::<i32>(
            &owner,
            "select consecutive_failures from integration_webhook"
        )
        .await,
        0
    );
}

async fn four_workers_send_each_delivery_once(server: &TempPostgres) {
    let owner = database(server).await;
    let (seen, port) = receiver().await;
    hook(
        &owner,
        "w-a",
        "h1",
        &format!("http://127.0.0.1:{port}/hook"),
        &json!(["payment.recorded"]),
        "active",
    )
    .await;
    for _ in 0..60 {
        fan_out(&owner, &event("w-a", "payment.recorded"))
            .await
            .unwrap();
    }
    let mut workers = Vec::new();
    for _ in 0..4 {
        let (pool, s) = (owner.clone(), sender());
        workers.push(tokio::spawn(async move {
            let mut sent = 0;
            loop {
                let n = run_due(&pool, &s, SERVER_SECRET, 7).await.unwrap();
                if n == 0 {
                    return sent;
                }
                sent += n;
            }
        }));
    }
    let mut total = 0;
    for w in workers {
        total += w.await.unwrap();
    }
    assert_eq!(total, 60);
    assert_eq!(
        seen.hits.lock().unwrap().len(),
        60,
        "the receiver was asked once per delivery"
    );
    assert_eq!(
        one::<i64>(
            &owner,
            "select count(*) from integration_delivery where status = 'delivered'"
        )
        .await,
        60
    );
}

async fn old_deliveries_are_forgotten_and_recent_ones_kept(server: &TempPostgres) {
    let owner = database(server).await;
    hook(
        &owner,
        "w-a",
        "h1",
        "http://127.0.0.1:9/hook",
        &json!(["payment.recorded"]),
        "active",
    )
    .await;
    fan_out(&owner, &event("w-a", "payment.recorded"))
        .await
        .unwrap();
    fan_out(&owner, &event("w-a", "payment.recorded"))
        .await
        .unwrap();
    sqlx::query("update integration_delivery set created_at = (now() at time zone 'utc') - interval '31 days' where id = (select id from integration_delivery limit 1)").execute(&owner).await.unwrap();
    assert_eq!(purge(&owner).await.unwrap(), 1);
    assert_eq!(
        one::<i64>(&owner, "select count(*) from integration_delivery").await,
        1
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn webhook_delivery() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    fan_out_reaches_exactly_the_endpoints_that_asked(&server).await;
    a_delivery_is_signed_so_the_receiver_can_verify_it(&server).await;
    a_rotated_secret_signs_beside_the_new_one_only_for_a_while(&server).await;
    failures_are_retried_with_growing_delays_then_given_up_on(&server).await;
    a_success_after_failures_clears_the_endpoints_count(&server).await;
    an_endpoint_that_says_it_is_gone_is_paused_and_its_owner_is_told(&server).await;
    ten_failures_in_a_row_pause_the_endpoint(&server).await;
    the_address_guard_holds_at_the_moment_of_connecting(&server).await;
    a_redirect_is_not_followed_and_nothing_the_receiver_says_is_kept(&server).await;
    a_slow_unreachable_or_unknown_receiver_is_reported_in_plain_words(&server).await;
    a_secret_that_cannot_be_opened_fails_the_delivery_without_blaming_the_receiver(&server).await;
    four_workers_send_each_delivery_once(&server).await;
    old_deliveries_are_forgotten_and_recent_ones_kept(&server).await;
}
