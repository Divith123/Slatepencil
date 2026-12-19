//! The private address an operator scrapes: `/metrics` in the Prometheus text format and `/health`.
//!
//! The worker and the maintenance binary serve exactly this, so it is written once. The API
//! serves its own metrics inside its router and does not use it.

use std::net::SocketAddr;

use axum::{Router, http::header, routing::get};
use tokio::sync::watch;

const TEXT_FORMAT: &str = "text/plain; version=0.0.4";

/// The routes: `/metrics` answers with whatever `render` returns, `/health` with `ok`.
pub fn router<F>(render: F) -> Router
where
    F: Fn() -> String + Clone + Send + Sync + 'static,
{
    Router::new()
        .route(
            "/metrics",
            get(move || {
                let render = render.clone();
                async move { ([(header::CONTENT_TYPE, TEXT_FORMAT)], render()) }
            }),
        )
        .route("/health", get(|| async { "ok" }))
}

/// Serves [`router`] on `address` until `shutdown` changes. A process keeps working without its
/// metrics, so a failure to bind or serve is logged and ends the task rather than the process.
pub async fn serve<F>(address: SocketAddr, render: F, mut shutdown: watch::Receiver<bool>)
where
    F: Fn() -> String + Clone + Send + Sync + 'static,
{
    tracing::info!(%address, "serving metrics");
    let served = async {
        let listener = tokio::net::TcpListener::bind(address).await?;
        axum::serve(listener, router(render))
            .with_graceful_shutdown(async move {
                let _ = shutdown.changed().await;
            })
            .await
    };
    if let Err(error) = served.await {
        tracing::error!(%error, "the metrics server stopped");
    }
}

#[cfg(test)]
mod tests {
    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode},
    };
    use tower::ServiceExt as _;

    use super::*;

    async fn get_body(path: &str) -> (StatusCode, Option<String>, String) {
        let response = router(|| "up 1\n".to_owned())
            .oneshot(Request::get(path).body(Body::empty()).expect("a request"))
            .await
            .expect("a response");
        let status = response.status();
        let kind = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let body = to_bytes(response.into_body(), 1024).await.expect("a body");
        (status, kind, String::from_utf8_lossy(&body).into_owned())
    }

    #[tokio::test]
    async fn metrics_are_text_in_the_prometheus_format() {
        let (status, kind, body) = get_body("/metrics").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(kind.as_deref(), Some(TEXT_FORMAT));
        assert_eq!(body, "up 1\n");
    }

    #[tokio::test]
    async fn health_says_ok_and_anything_else_is_not_served() {
        assert_eq!(get_body("/health").await.2, "ok");
        assert_eq!(get_body("/secrets").await.0, StatusCode::NOT_FOUND);
    }
}
