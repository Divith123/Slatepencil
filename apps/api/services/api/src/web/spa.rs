//! Serves the built single-page app, and answers an unknown API address with the API's own 404.

use axum::{
    body::Body,
    http::{HeaderName, HeaderValue, Request, Response},
    response::IntoResponse,
};
use tower::ServiceExt;
use tower_http::services::{ServeDir, ServeFile};

use super::{WebSettings, is_service_path};
use crate::error::AppError;
use api_contract::ApiError;

const NOT_THERE: &str = "That route does not exist.";

fn csp(https: bool) -> String {
    let mut policy = vec![
        "default-src 'self'",
        "script-src 'self'",
        "style-src 'self' 'unsafe-inline'",
        "img-src 'self' data: blob: https:",
        "font-src 'self' data:",
        "connect-src 'self' https://cdn.jsdelivr.net",
        "object-src 'none'",
        "base-uri 'self'",
        "form-action 'self'",
        "frame-ancestors 'none'",
    ];
    if https {
        policy.push("upgrade-insecure-requests");
    }
    policy.join("; ")
}

fn set(response: &mut Response<Body>, name: &'static str, value: &str, replace: bool) {
    let Ok(value) = HeaderValue::from_str(value) else {
        return;
    };
    let name = HeaderName::from_static(name);
    if replace || !response.headers().contains_key(&name) {
        response.headers_mut().insert(name, value);
    }
}

/// The answer for a request no API route matched: a page of the app, a file of the app, or 404.
pub async fn fallback(settings: &WebSettings, request: Request<Body>) -> Response<Body> {
    let path = request.uri().path().to_owned();
    let Some(dist) = settings.dist.as_ref().filter(|_| !is_service_path(&path)) else {
        return AppError(ApiError::not_found(NOT_THERE)).into_response();
    };
    let index = dist.join("index.html");
    let service = ServeDir::new(dist)
        .append_index_html_on_directories(false)
        .fallback(ServeFile::new(index));
    let response = match service.oneshot(request).await {
        Ok(response) => response,
        Err(never) => match never {},
    };
    let is_asset = path.starts_with("/assets/");
    let mut response = response.map(Body::new);
    if response.status().is_success() {
        // Hashed build output never changes; the page that names it must always be read fresh.
        let cache = if is_asset {
            "public, max-age=31536000, immutable"
        } else {
            "no-cache"
        };
        set(&mut response, "cache-control", cache, true);
    }
    set(
        &mut response,
        "content-security-policy",
        &csp(settings.https),
        true,
    );
    set(
        &mut response,
        "permissions-policy",
        "camera=(self), geolocation=(self), microphone=()",
        true,
    );
    set(
        &mut response,
        "cross-origin-opener-policy",
        "same-origin",
        true,
    );
    set(&mut response, "x-frame-options", "DENY", true);
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn pages_fall_back_to_index_and_api_paths_do_not() {
        let dir = tempfile::tempdir().expect("dir");
        std::fs::write(dir.path().join("index.html"), "<p>app</p>").expect("index");
        std::fs::create_dir(dir.path().join("assets")).expect("assets");
        std::fs::write(dir.path().join("assets/a.js"), "1").expect("asset");
        let settings = WebSettings {
            dist: Some(dir.path().to_path_buf()),
            ..WebSettings::default()
        };

        let page = fallback(
            &settings,
            Request::get("/students/9")
                .body(Body::empty())
                .expect("req"),
        )
        .await;
        assert_eq!(page.status(), 200);
        assert_eq!(page.headers()["cache-control"], "no-cache");
        assert!(
            page.headers()["content-security-policy"]
                .to_str()
                .expect("csp")
                .contains("script-src 'self'")
        );

        let asset = fallback(
            &settings,
            Request::get("/assets/a.js")
                .body(Body::empty())
                .expect("req"),
        )
        .await;
        assert!(
            asset.headers()["cache-control"]
                .to_str()
                .expect("cc")
                .contains("immutable")
        );

        let api = fallback(
            &settings,
            Request::get("/v1/nothing")
                .body(Body::empty())
                .expect("req"),
        )
        .await;
        assert_eq!(api.status(), 404);
    }

    #[tokio::test]
    async fn without_a_dist_everything_is_a_404() {
        let response = fallback(
            &WebSettings::default(),
            Request::get("/login").body(Body::empty()).expect("req"),
        )
        .await;
        assert_eq!(response.status(), 404);
    }
}
