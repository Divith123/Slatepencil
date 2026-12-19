//! Refuses a cookie-authenticated write that a page on another origin sent.
//!
//! A browser attaches the session cookie to any request to this origin, whoever made the page that
//! sent it. For a write (`POST`, `PUT`, `PATCH`, `DELETE`) that carries a cookie, this layer asks the
//! browser's own evidence: the `Origin` header must be this origin or one that was configured, and
//! `Sec-Fetch-Site`, when the browser sends it, must not say the request came from elsewhere.
//! Callers without a cookie (the mobile app, scripts) are not browsers acting for a cookie and pass.

use api_contract::ApiError;
use axum::{
    extract::{Request, State},
    http::{HeaderMap, Method, header},
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::{error::AppError, state::AppState};

fn header_str<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

/// Whether the request is a cookie-carrying write that does not come from an allowed origin.
#[must_use]
pub fn is_cross_site(method: &Method, headers: &HeaderMap, allowed: &[String]) -> bool {
    if matches!(*method, Method::GET | Method::HEAD | Method::OPTIONS) {
        return false;
    }
    if !headers.contains_key(header::COOKIE) {
        return false;
    }
    if let Some(origin) = header_str(headers, "origin") {
        let own = header_str(headers, "host").is_some_and(|host| {
            origin
                .split_once("://")
                .is_some_and(|(_, rest)| rest.eq_ignore_ascii_case(host))
        });
        return !(own
            || allowed
                .iter()
                .any(|entry| entry.eq_ignore_ascii_case(origin)));
    }
    // No Origin: the fetch metadata is all there is. Only a browser's own request says "same-origin".
    header_str(headers, "sec-fetch-site")
        .is_some_and(|site| !matches!(site, "same-origin" | "none"))
}

/// The layer: answers 403 before the handler when [`is_cross_site`].
pub async fn layer(State(state): State<AppState>, request: Request, next: Next) -> Response {
    if is_cross_site(
        request.method(),
        request.headers(),
        &state.web.allowed_origins,
    ) {
        return AppError(ApiError::Forbidden(
            "That request did not come from this site.".to_owned(),
        ))
        .into_response();
    }
    next.run(request).await
}

#[cfg(test)]
mod tests {
    use axum::http::{HeaderValue, header};

    use super::*;

    fn headers(pairs: &[(&str, &str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in pairs {
            map.insert(
                header::HeaderName::from_bytes(name.as_bytes()).expect("name"),
                HeaderValue::from_str(value).expect("value"),
            );
        }
        map
    }

    #[test]
    fn reads_and_cookieless_callers_pass() {
        let cross = headers(&[("cookie", "s=1"), ("origin", "https://evil.example")]);
        assert!(!is_cross_site(&Method::GET, &cross, &[]));
        let bearer = headers(&[("origin", "https://evil.example")]);
        assert!(!is_cross_site(&Method::POST, &bearer, &[]));
    }

    #[test]
    fn a_write_from_this_origin_passes_and_one_from_elsewhere_does_not() {
        let own = headers(&[
            ("cookie", "s=1"),
            ("host", "app.example.org"),
            ("origin", "https://app.example.org"),
        ]);
        assert!(!is_cross_site(&Method::POST, &own, &[]));
        let other = headers(&[
            ("cookie", "s=1"),
            ("host", "app.example.org"),
            ("origin", "https://evil.example"),
        ]);
        assert!(is_cross_site(&Method::DELETE, &other, &[]));
        let null = headers(&[
            ("cookie", "s=1"),
            ("host", "app.example.org"),
            ("origin", "null"),
        ]);
        assert!(is_cross_site(&Method::PATCH, &null, &[]));
    }

    #[test]
    fn a_configured_origin_passes() {
        let allowed = vec!["https://admin.example.org".to_owned()];
        let request = headers(&[
            ("cookie", "s=1"),
            ("host", "api.example.org"),
            ("origin", "https://admin.example.org"),
        ]);
        assert!(!is_cross_site(&Method::PUT, &request, &allowed));
    }

    #[test]
    fn without_an_origin_the_fetch_metadata_decides() {
        let cross = headers(&[("cookie", "s=1"), ("sec-fetch-site", "cross-site")]);
        assert!(is_cross_site(&Method::POST, &cross, &[]));
        let sibling = headers(&[("cookie", "s=1"), ("sec-fetch-site", "same-site")]);
        assert!(is_cross_site(&Method::POST, &sibling, &[]));
        let own = headers(&[("cookie", "s=1"), ("sec-fetch-site", "same-origin")]);
        assert!(!is_cross_site(&Method::POST, &own, &[]));
        let none = headers(&[("cookie", "s=1")]);
        assert!(!is_cross_site(&Method::POST, &none, &[]));
    }
}
