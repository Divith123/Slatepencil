//! Rate limits over real HTTP: the router, the limiter and the cookie check, with no database.
//!
//! A request that passes the limiter reaches a handler and fails there (401 without a session,
//! 503 with one, because there is nothing to connect to); that is enough to tell "allowed" from
//! "refused with 429".

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use std::{net::SocketAddr, time::Duration};

use api::{
    app::app,
    limit::{Limiter, Proxies},
    state::AppState,
};
use authz::cookie::sign_token;
use axum::{Router, body::Body, extract::ConnectInfo};
use http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

const SECRET: &str = "synthetic-test-secret-0123456789abcdef";

fn router(limiter: Option<Limiter>) -> Router {
    let pool = PgPoolOptions::new()
        .acquire_timeout(Duration::from_millis(200))
        .connect_lazy("postgres://nobody@127.0.0.1:1/none")
        .unwrap();
    let state = AppState::new(pool, SECRET, false);
    app(match limiter {
        Some(limiter) => state.with_limiter(limiter),
        None => state,
    })
}

struct Answer {
    status: StatusCode,
    retry_after: Option<String>,
    content_type: Option<String>,
    body: Value,
}

async fn call(
    router: &Router,
    method: &str,
    path: &str,
    peer: &str,
    headers: &[(&str, &str)],
) -> Answer {
    let mut request = Request::builder().method(method).uri(path);
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let addr: SocketAddr = format!("{peer}:50000").parse().unwrap();
    let request = request
        .extension(ConnectInfo(addr))
        .body(Body::empty())
        .unwrap();
    let response = router.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let header_of = |name| {
        response
            .headers()
            .get(name)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned)
    };
    let retry_after = header_of(header::RETRY_AFTER);
    let content_type = header_of(header::CONTENT_TYPE);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    Answer {
        status,
        retry_after,
        content_type,
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    }
}

fn session_cookie(token: &str) -> String {
    format!(
        "better-auth.session_token={}",
        sign_token(token, SECRET).unwrap()
    )
}

const PUBLIC: &str = "/v1/certificate-checks/ABCD-1234";
const ARRIVE: &str = "/v1/gate/visits/arrive";

#[tokio::test]
async fn a_caller_over_the_limit_is_refused_with_429_and_a_wait() {
    let router = router(Some(Limiter::new(Proxies::none())));
    for n in 1..=20 {
        let a = call(&router, "GET", PUBLIC, "198.51.100.1", &[]).await;
        assert_ne!(a.status, StatusCode::TOO_MANY_REQUESTS, "request {n}");
    }
    let refused = call(&router, "GET", PUBLIC, "198.51.100.1", &[]).await;
    assert_eq!(refused.status, StatusCode::TOO_MANY_REQUESTS);
    let wait: u64 = refused.retry_after.unwrap().parse().unwrap();
    assert!((1..=61).contains(&wait), "{wait}");
    assert_eq!(
        refused.content_type.as_deref(),
        Some("application/problem+json")
    );
    assert_eq!(refused.body["code"], "rate-limited");
    assert_eq!(refused.body["status"], 429);
    assert!(
        refused.body["detail"]
            .as_str()
            .unwrap()
            .starts_with("Too many requests. Try again in ")
    );
    assert!(refused.body["traceId"].is_string());

    // Another address has its own count, and so does another route of the same address.
    let other = call(&router, "GET", PUBLIC, "198.51.100.2", &[]).await;
    assert_ne!(other.status, StatusCode::TOO_MANY_REQUESTS);
    let elsewhere = call(&router, "GET", "/v1/students", "198.51.100.1", &[]).await;
    assert_eq!(elsewhere.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_stranger_cannot_pick_the_address_it_is_counted_under() {
    let router = router(Some(Limiter::new(Proxies::none())));
    for _ in 0..20 {
        call(&router, "GET", PUBLIC, "198.51.100.1", &[]).await;
    }
    // Claiming to be someone else changes nothing when the connection is not from a proxy.
    let forged = call(
        &router,
        "GET",
        PUBLIC,
        "198.51.100.1",
        &[("x-forwarded-for", "203.0.113.77")],
    )
    .await;
    assert_eq!(forged.status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn behind_a_trusted_proxy_each_client_is_counted_under_its_own_address() {
    let router = router(Some(Limiter::new(Proxies::parse("10.0.0.0/8").unwrap())));
    let via = |client: &'static str| {
        let router = router.clone();
        async move {
            call(
                &router,
                "GET",
                PUBLIC,
                "10.0.0.1",
                &[("x-forwarded-for", client)],
            )
            .await
        }
    };
    for _ in 0..20 {
        assert_ne!(
            via("203.0.113.5").await.status,
            StatusCode::TOO_MANY_REQUESTS
        );
    }
    assert_eq!(
        via("203.0.113.5").await.status,
        StatusCode::TOO_MANY_REQUESTS
    );
    assert_ne!(
        via("203.0.113.6").await.status,
        StatusCode::TOO_MANY_REQUESTS
    );
    // A client that puts a fake address first still lands on the one the proxy appended.
    assert_eq!(
        via("9.9.9.9, 203.0.113.5").await.status,
        StatusCode::TOO_MANY_REQUESTS
    );
}

#[tokio::test]
async fn a_signed_in_route_counts_each_session_apart_and_ignores_made_up_cookies() {
    let router = router(Some(Limiter::new(Proxies::none())));
    let a = session_cookie("token-of-session-a");
    let b = session_cookie("token-of-session-b");
    let with = |cookie: &str| [("cookie", cookie.to_owned())];
    for n in 1..=10 {
        let h = with(&a);
        let r = call(
            &router,
            "POST",
            ARRIVE,
            "198.51.100.1",
            &[("cookie", &h[0].1)],
        )
        .await;
        assert_ne!(r.status, StatusCode::TOO_MANY_REQUESTS, "request {n}");
    }
    let h = with(&a);
    assert_eq!(
        call(
            &router,
            "POST",
            ARRIVE,
            "198.51.100.1",
            &[("cookie", &h[0].1)]
        )
        .await
        .status,
        StatusCode::TOO_MANY_REQUESTS
    );
    // Staff behind one public address do not share a limit.
    let h = with(&b);
    assert_ne!(
        call(
            &router,
            "POST",
            ARRIVE,
            "198.51.100.1",
            &[("cookie", &h[0].1)]
        )
        .await
        .status,
        StatusCode::TOO_MANY_REQUESTS
    );
    // Cookies with a wrong signature are worth nothing: rotating them does not buy a fresh count.
    let mut refused = 0;
    for n in 0..14 {
        let forged = format!("better-auth.session_token=made-up-{n}.AAAA");
        let r = call(
            &router,
            "POST",
            ARRIVE,
            "198.51.100.9",
            &[("cookie", &forged)],
        )
        .await;
        if r.status == StatusCode::TOO_MANY_REQUESTS {
            refused += 1;
        }
    }
    assert_eq!(
        refused, 4,
        "14 forged cookies from one address share one count of 10"
    );
}

#[tokio::test]
async fn everything_else_gets_the_default_and_the_probes_get_none() {
    let router = router(Some(Limiter::new(Proxies::none())));
    for n in 1..=600 {
        let r = call(&router, "GET", "/v1/students", "198.51.100.1", &[]).await;
        assert_eq!(r.status, StatusCode::UNAUTHORIZED, "request {n}");
    }
    assert_eq!(
        call(&router, "GET", "/v1/students", "198.51.100.1", &[])
            .await
            .status,
        StatusCode::TOO_MANY_REQUESTS
    );
    for _ in 0..700 {
        let r = call(&router, "GET", "/health", "198.51.100.1", &[]).await;
        assert_eq!(r.status, StatusCode::OK);
    }
    // A path nobody serves is a 404 and costs no count.
    for _ in 0..700 {
        let r = call(&router, "GET", "/v1/nope", "198.51.100.3", &[]).await;
        assert_eq!(r.status, StatusCode::NOT_FOUND);
    }
}

#[tokio::test]
async fn without_a_limiter_nothing_is_limited() {
    let router = router(None);
    for _ in 0..40 {
        let r = call(&router, "GET", PUBLIC, "198.51.100.1", &[]).await;
        assert_ne!(r.status, StatusCode::TOO_MANY_REQUESTS);
    }
}
