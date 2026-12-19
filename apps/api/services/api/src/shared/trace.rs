//! A trace id for every request, readable wherever an error is turned into a response.

use axum::{extract::Request, http::HeaderValue, middleware::Next, response::Response};
use uuid::Uuid;

tokio::task_local! {
    /// The id of the request being handled.
    pub static TRACE_ID: String;
}

/// The id of the current request, or `-` outside one.
#[must_use]
pub fn current() -> String {
    TRACE_ID
        .try_with(Clone::clone)
        .unwrap_or_else(|_| "-".to_owned())
}

/// Gives the request an id (a well-formed `x-request-id` from the caller is kept), makes it
/// readable through [`current`], logs the request, and echoes the id on the response.
pub async fn layer(request: Request, next: Next) -> Response {
    let id = request
        .headers()
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .filter(|v| {
            (8..=64).contains(&v.len())
                && v.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        })
        .map_or_else(|| Uuid::new_v4().to_string(), str::to_owned);
    let method = request.method().clone();
    // The path template, never the concrete path: ids in a URL are identifiers of people.
    let route = request
        .extensions()
        .get::<axum::extract::MatchedPath>()
        .map_or_else(|| "unmatched".to_owned(), |p| p.as_str().to_owned());
    let started = std::time::Instant::now();
    let mut response = TRACE_ID.scope(id.clone(), next.run(request)).await;
    tracing::info!(%method, route, status = response.status().as_u16(), ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX), trace_id = %id, "request");
    if let Ok(value) = HeaderValue::from_str(&id) {
        response.headers_mut().insert("x-request-id", value);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outside_a_request_the_trace_id_is_a_dash() {
        assert_eq!(current(), "-");
    }
}
