//! The mail drivers: what Resend is sent, how its answers are judged, and that the log driver
//! sends nothing.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use std::sync::{Arc, Mutex};

use axum::{Router, body::Bytes, extract::State, http::HeaderMap, http::StatusCode, routing::post};
use domain_operations::mail::{Rendered, WebhookAlert};
use integration::mail::{LogMailer, MailError, Mailer, Message, Resend, redact_address};
use observability::Secret;
use serde_json::{Value, json};

const KEY: &str = "re_test_key_that_must_never_be_printed";

type Seen = Arc<Mutex<Vec<(HeaderMap, Value)>>>;

#[derive(Clone)]
struct Provider {
    seen: Seen,
    answer: Arc<Mutex<(StatusCode, String)>>,
}

async fn take(
    State(state): State<Provider>,
    headers: HeaderMap,
    body: Bytes,
) -> (StatusCode, String) {
    state.seen.lock().unwrap().push((
        headers,
        serde_json::from_slice(&body).unwrap_or(Value::Null),
    ));
    state.answer.lock().unwrap().clone()
}

async fn provider(status: StatusCode, body: &str) -> (Provider, String) {
    let state = Provider {
        seen: Seen::default(),
        answer: Arc::new(Mutex::new((status, body.to_owned()))),
    };
    let app = Router::new()
        .route("/emails", post(take))
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!(
        "http://127.0.0.1:{}/emails",
        listener.local_addr().unwrap().port()
    );
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (state, address)
}

fn page() -> Rendered {
    WebhookAlert {
        home_url: "https://app.example.test",
        workspace_name: "Maple",
        webhook_name: "Accounts",
        reason: "It answered 410.",
        url: "https://app.example.test/settings",
        year: 2026,
    }
    .render()
}

fn message(key: Option<&str>) -> Message {
    Message::new("owner@school.example", page(), key.map(str::to_owned))
}

fn resend(address: &str) -> Resend {
    Resend::at(
        address,
        Secret::new(KEY.to_owned()),
        "Slatepencil <no-reply@example.test>".to_owned(),
    )
    .unwrap()
}

#[tokio::test]
async fn resend_is_sent_what_the_legacy_sent_it() {
    let (state, address) = provider(StatusCode::OK, r#"{"id":"em_123"}"#).await;
    let sent = resend(&address)
        .send(&message(Some("evt-1-abc")))
        .await
        .unwrap();
    assert_eq!((sent.id.as_str(), sent.driver), ("em_123", "resend"));

    let seen = state.seen.lock().unwrap();
    let (headers, body) = &seen[0];
    assert_eq!(
        headers["authorization"].to_str().unwrap(),
        format!("Bearer {KEY}")
    );
    assert_eq!(headers["content-type"], "application/json");
    assert_eq!(headers["idempotency-key"], "evt-1-abc");
    assert_eq!(body["from"], "Slatepencil <no-reply@example.test>");
    assert_eq!(body["to"], json!(["owner@school.example"]));
    assert_eq!(
        body["subject"],
        "Maple: the webhook \u{201c}Accounts\u{201d} was stopped"
    );
    assert!(
        body["html"]
            .as_str()
            .unwrap()
            .contains("cid:slatepencil-wordmark")
    );
    assert_ne!(body["text"].as_str().unwrap(), "");
    let attachments = body["attachments"].as_array().unwrap();
    assert_eq!(attachments.len(), 2);
    assert_eq!(
        (
            attachments[0]["filename"].clone(),
            attachments[0]["content_type"].clone(),
            attachments[0]["content_id"].clone()
        ),
        (
            json!("slatepencil.png"),
            json!("image/png"),
            json!("slatepencil-wordmark")
        )
    );
    assert!(attachments[1]["content"].as_str().unwrap().len() > 100);
}

#[tokio::test]
async fn without_a_key_no_idempotency_header_is_sent() {
    let (state, address) = provider(StatusCode::OK, "{}").await;
    let sent = resend(&address).send(&message(None)).await.unwrap();
    assert_eq!(
        sent.id, "resend",
        "an answer without an id still counts as taken"
    );
    assert!(
        state.seen.lock().unwrap()[0]
            .0
            .get("idempotency-key")
            .is_none()
    );
}

#[tokio::test]
async fn an_answer_is_judged_by_whether_trying_again_can_help() {
    for (status, transient) in [
        (StatusCode::TOO_MANY_REQUESTS, true),
        (StatusCode::INTERNAL_SERVER_ERROR, true),
        (StatusCode::BAD_GATEWAY, true),
        (StatusCode::CONFLICT, true),
        (StatusCode::UNAUTHORIZED, true),
        (StatusCode::FORBIDDEN, true),
        (StatusCode::UNPROCESSABLE_ENTITY, false),
        (StatusCode::BAD_REQUEST, false),
        (StatusCode::NOT_FOUND, false),
    ] {
        let (_, address) = provider(
            status,
            r#"{"name":"validation_error","message":"The address owner@school.example is not valid."}"#,
        )
        .await;
        let error = resend(&address).send(&message(None)).await.unwrap_err();
        assert_eq!(error.is_transient(), transient, "{status}");
        let said = error.reason();
        assert!(
            said.starts_with(&format!("Resend answered {}", status.as_u16())),
            "{said}"
        );
        assert!(
            !said.contains("owner@school.example"),
            "an address is not repeated: {said}"
        );
        assert!(!said.contains(KEY));
    }
}

#[tokio::test]
async fn an_unreachable_provider_is_a_transient_failure_that_names_no_key_or_address() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!(
        "http://127.0.0.1:{}/emails",
        listener.local_addr().unwrap().port()
    );
    drop(listener);
    let error = resend(&address).send(&message(None)).await.unwrap_err();
    assert!(matches!(error, MailError::Transient(_)));
    assert!(!error.to_string().contains(KEY));
    assert!(!error.to_string().contains("owner@"));
}

#[test]
fn the_key_never_shows_in_debug_output() {
    let driver = resend("http://127.0.0.1:1/emails");
    assert!(!format!("{driver:?}").contains(KEY));
}

#[tokio::test]
async fn the_log_driver_takes_a_message_and_sends_nothing() {
    let sent = LogMailer.send(&message(None)).await.unwrap();
    assert!(sent.id.starts_with("log-"));
    assert_eq!(sent.driver, "log");
    assert_ne!(
        sent.id,
        LogMailer.send(&message(None)).await.unwrap().id,
        "every message has its own id"
    );
    assert_eq!(
        redact_address("owner@school.example"),
        "o***@school.example"
    );
}
