//! Cases of the fee receipt slice: door.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use http::StatusCode;
use serde_json::json;

use super::{A, B, Fixture, pay};

pub(crate) async fn probes_and_the_door(f: &Fixture) {
    let w = &f.world;
    assert_eq!(
        w.call("GET", "/health", None, &[], None).await.status,
        StatusCode::OK
    );
    assert_eq!(
        w.call("GET", "/ready", None, &[], None).await.status,
        StatusCode::OK
    );
    let missing = w.call("GET", "/v1/nothing-here", None, &[], None).await;
    assert_eq!(
        (missing.status, missing.code()),
        (StatusCode::NOT_FOUND, "not-found")
    );
    assert!(
        missing.headers["content-type"]
            .to_str()
            .unwrap()
            .starts_with("application/problem+json")
    );
    assert!(
        missing.body["traceId"]
            .as_str()
            .is_some_and(|t| t.len() >= 8)
    );
    assert_eq!(missing.headers["x-content-type-options"], "nosniff");
    assert_eq!(missing.headers["cache-control"], "no-store");
}

pub(crate) async fn request_ids_are_kept_when_sane_and_replaced_when_not(f: &Fixture) {
    let w = &f.world;
    let kept = w
        .call(
            "GET",
            "/health",
            None,
            &[("x-request-id", "caller-trace-0001")],
            None,
        )
        .await;
    assert_eq!(kept.headers["x-request-id"], "caller-trace-0001");
    let replaced = w
        .call(
            "GET",
            "/health",
            None,
            &[("x-request-id", "bad id with spaces")],
            None,
        )
        .await;
    let id = replaced.headers["x-request-id"].to_str().unwrap();
    assert!(id.len() == 36 && id != "bad id with spaces", "{id}");
    let problem = w
        .call(
            "GET",
            "/v1/nothing",
            None,
            &[("x-request-id", "caller-trace-0002")],
            None,
        )
        .await;
    assert_eq!(
        problem.body["traceId"], "caller-trace-0002",
        "the id in the body is the id on the response"
    );
}

pub(crate) async fn malformed_requests_and_unknown_ids(f: &Fixture) {
    let w = &f.world;
    let odd_key = w
        .post(
            "/v1/fees/payments",
            &f.accountant,
            &json!({"studentId": f.student, "amount": 1, "method": "cash", "clientRequestId": 5}),
        )
        .await;
    assert_eq!(
        (odd_key.status, odd_key.body["detail"].as_str().unwrap()),
        (
            StatusCode::BAD_REQUEST,
            "That request id is not in a usable form."
        )
    );
    let not_an_id = w.get("/v1/fees/payments/not-a-uuid", &f.accountant).await;
    assert_eq!(
        (not_an_id.status, not_an_id.body["detail"].as_str().unwrap()),
        (StatusCode::NOT_FOUND, "That record was not found.")
    );
    let unknown = w
        .get(
            "/v1/fees/payments/00000000-0000-4000-8000-0000000000ee",
            &f.accountant,
        )
        .await;
    assert_eq!(
        (unknown.status, unknown.body["detail"].as_str().unwrap()),
        (StatusCode::NOT_FOUND, "That receipt was not found.")
    );
}

pub(crate) async fn a_database_that_is_down_is_a_503_not_a_500_and_not_a_leak(f: &Fixture) {
    let down = f.world.with_closed_pool();
    let ready = down.call("GET", "/ready", None, &[], None).await;
    assert_eq!(ready.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        down.call("GET", "/health", None, &[], None).await.status,
        StatusCode::OK,
        "liveness does not depend on the database"
    );
    let paying = down
        .post("/v1/fees/payments", &f.accountant, &pay(&f.student, 1000))
        .await;
    assert_eq!(
        (paying.status, paying.code()),
        (StatusCode::SERVICE_UNAVAILABLE, "unavailable")
    );
    assert!(
        !paying.body.to_string().to_lowercase().contains("pool"),
        "{}",
        paying.body
    );
}

pub(crate) async fn who_may_enter(f: &Fixture) {
    let w = &f.world;
    let body = pay(&f.student, 1000);
    // no cookie, a forged cookie, a cookie signed with another secret
    for cookie in [
        None,
        Some("better-auth.session_token=forged.AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="),
        Some("garbage"),
    ] {
        let reply = w
            .call("POST", "/v1/fees/payments", cookie, &[], Some(&body))
            .await;
        assert_eq!(
            (reply.status, reply.code()),
            (StatusCode::UNAUTHORIZED, "unauthenticated"),
            "{cookie:?}"
        );
    }
    let forged = format!(
        "better-auth.session_token={}",
        authz::cookie::sign_token(
            "token-accountant-0123456789abcdef",
            "another-secret-another-secret-123"
        )
        .unwrap()
    );
    assert_eq!(
        w.call("POST", "/v1/fees/payments", Some(&forged), &[], Some(&body))
            .await
            .status,
        StatusCode::UNAUTHORIZED
    );

    // an expired session is a signed-out one
    sqlx::query("update session set expires_at = (now() at time zone 'utc') - interval '1 second' where id = 's-accountant'")
        .execute(&w.owner).await.unwrap();
    assert_eq!(
        w.post("/v1/fees/payments", &f.accountant, &body)
            .await
            .status,
        StatusCode::UNAUTHORIZED
    );
    sqlx::query("update session set expires_at = (now() at time zone 'utc') + interval '1 day' where id = 's-accountant'")
        .execute(&w.owner).await.unwrap();

    // roles: a teacher cannot take or read fees; a parent holds no permission at all
    for (who, cookie) in [("teacher", &f.teacher), ("guardian", &f.guardian)] {
        let post = w.post("/v1/fees/payments", cookie, &body).await;
        assert_eq!(
            (post.status, post.code()),
            (StatusCode::FORBIDDEN, "forbidden"),
            "{who}"
        );
        assert_eq!(
            w.get(
                "/v1/fees/payments/00000000-0000-4000-8000-000000000001",
                cookie
            )
            .await
            .status,
            StatusCode::FORBIDDEN,
            "{who}"
        );
    }
    assert!(
        w.post("/v1/fees/payments", &f.teacher, &body).await.body["detail"]
            .as_str()
            .unwrap()
            .contains("Teacher")
    );

    // a signed-in person who belongs to no institution yet is told to finish setting up
    let (_, loner) = w.person("loner").await;
    assert_eq!(
        w.post("/v1/fees/payments", &loner, &body).await.status,
        StatusCode::NOT_FOUND
    );

    // a tab that shows another institution than the account works in is told to reload
    let stale = w
        .call(
            "POST",
            "/v1/fees/payments",
            Some(&f.accountant),
            &[("x-workspace-id", B)],
            Some(&body),
        )
        .await;
    assert_eq!(
        (stale.status, stale.code()),
        (StatusCode::CONFLICT, "workspace-changed")
    );
    // and one that shows the right institution is let through to the rules
    let right = w
        .call(
            "POST",
            "/v1/fees/payments",
            Some(&f.accountant),
            &[("x-workspace-id", A)],
            Some(&pay(&f.student, 1)),
        )
        .await;
    assert_eq!(right.status, StatusCode::CREATED);
    sqlx::query("delete from fee_payment_line")
        .execute(&w.owner)
        .await
        .unwrap();
    sqlx::query("delete from fee_payment")
        .execute(&w.owner)
        .await
        .unwrap();
    sqlx::query("delete from fee_receipt_counter")
        .execute(&w.owner)
        .await
        .unwrap();
    sqlx::query("delete from outbox_event")
        .execute(&w.owner)
        .await
        .unwrap();
    sqlx::query("delete from record_activity")
        .execute(&w.owner)
        .await
        .unwrap();
}
