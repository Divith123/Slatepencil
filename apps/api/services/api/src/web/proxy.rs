//! `/api/auth/*` forwarded to the sign-in host, so the browser talks to one origin.
//!
//! The upstream is fixed by configuration and only the sign-in path prefix is routed here, so this is
//! not a general proxy. Only the headers sign-in needs travel in either direction.

use std::{net::SocketAddr, path::Path, time::Duration};

use api_contract::ApiError;
use axum::{
    body::Body,
    extract::{ConnectInfo, Request, State},
    http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};

use crate::{config::ConfigError, error::AppError, state::AppState};

/// The most a sign-in request body may be.
const BODY_MAX: usize = 256 * 1024;
const TIMEOUT: Duration = Duration::from_secs(15);

const FORWARD: [HeaderName; 9] = [
    header::COOKIE,
    header::CONTENT_TYPE,
    header::ACCEPT,
    header::ACCEPT_LANGUAGE,
    header::USER_AGENT,
    header::ORIGIN,
    header::REFERER,
    HeaderName::from_static("expo-origin"),
    HeaderName::from_static("x-skip-oauth-proxy"),
];
const RETURN: [HeaderName; 6] = [
    header::CONTENT_TYPE,
    header::LOCATION,
    header::CACHE_CONTROL,
    header::WWW_AUTHENTICATE,
    header::RETRY_AFTER,
    header::CONTENT_DISPOSITION,
];

/// The configured transport and connection pool for the sign-in handler.
#[derive(Debug, Clone)]
pub struct AuthUpstream {
    origin: reqwest::Url,
    client: reqwest::Client,
}

impl AuthUpstream {
    pub(crate) fn from_lookup(
        get: &impl Fn(&str) -> Option<String>,
    ) -> Result<Option<Self>, ConfigError> {
        let setting = |key| {
            get(key)
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty())
        };
        let builder = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(TIMEOUT)
            .no_proxy();
        let (key, origin, builder) = if let Some(path) = setting("SLATEPENCIL_AUTH_SOCKET") {
            let key = "SLATEPENCIL_AUTH_SOCKET";
            let path = Path::new(&path);
            (
                key,
                origin_of("http://localhost", key)?,
                with_socket(builder, path)?,
            )
        } else if let Some(origin) = setting("SLATEPENCIL_AUTH_ORIGIN") {
            let key = "SLATEPENCIL_AUTH_ORIGIN";
            (key, origin_of(&origin, key)?, builder)
        } else {
            return Ok(None);
        };
        let client = builder.build().map_err(|_| ConfigError::Invalid {
            name: key,
            reason: "cannot create the sign-in connection",
        })?;
        Ok(Some(Self { origin, client }))
    }
}

fn origin_of(value: &str, name: &'static str) -> Result<reqwest::Url, ConfigError> {
    reqwest::Url::parse(value)
        .ok()
        .filter(|url| {
            matches!(url.scheme(), "http" | "https")
                && url.has_host()
                && url.username().is_empty()
                && url.password().is_none()
                && url.path() == "/"
                && url.query().is_none()
                && url.fragment().is_none()
        })
        .ok_or(ConfigError::Invalid {
            name,
            reason: "must be an HTTP or HTTPS origin",
        })
}

fn with_socket(
    builder: reqwest::ClientBuilder,
    path: &Path,
) -> Result<reqwest::ClientBuilder, ConfigError> {
    #[cfg(unix)]
    {
        if !path.is_absolute() {
            return Err(ConfigError::Invalid {
                name: "SLATEPENCIL_AUTH_SOCKET",
                reason: "must be an absolute socket path",
            });
        }
        Ok(builder.unix_socket(path))
    }
    #[cfg(not(unix))]
    {
        let _ = (builder, path);
        Err(ConfigError::Invalid {
            name: "SLATEPENCIL_AUTH_SOCKET",
            reason: "Unix sockets are unavailable on this platform",
        })
    }
}

/// The request headers the sign-in host is shown, with the address the browser used.
fn forwarded(from: &HeaderMap, https: bool) -> HeaderMap {
    let mut out = HeaderMap::new();
    for name in &FORWARD {
        for value in from.get_all(name) {
            out.append(name.clone(), value.clone());
        }
    }
    if let Some(host) = from.get(header::HOST) {
        out.insert(HeaderName::from_static("x-forwarded-host"), host.clone());
    }
    out.insert(
        HeaderName::from_static("x-forwarded-proto"),
        HeaderValue::from_static(if https { "https" } else { "http" }),
    );
    out
}

/// Forwards the request to the sign-in host and returns its answer.
pub async fn auth(State(state): State<AppState>, request: Request) -> Response {
    let Some(upstream) = state.web.auth.as_ref() else {
        return AppError(ApiError::not_found("That route does not exist.")).into_response();
    };
    let (parts, body) = request.into_parts();
    let mut url = upstream.origin.clone();
    url.set_path(parts.uri.path());
    url.set_query(parts.uri.query());
    if !matches!(url.path(), "/api/auth" | "/api/meta/auth")
        && !url.path().starts_with("/api/auth/")
    {
        return AppError(ApiError::not_found("That route does not exist.")).into_response();
    }
    let Ok(bytes) = axum::body::to_bytes(body, BODY_MAX).await else {
        return AppError(ApiError::TooLarge).into_response();
    };
    let mut headers = forwarded(&parts.headers, state.web.https);
    let peer = parts
        .extensions
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ConnectInfo(addr)| addr.ip());
    let claimed = parts
        .headers
        .get("x-forwarded-for")
        .and_then(|value| value.to_str().ok());
    let caller = state
        .limiter
        .as_ref()
        .map_or(peer, |limiter| limiter.client(peer, claimed));
    if let Some(address) = caller.and_then(|ip| HeaderValue::from_str(&ip.to_string()).ok()) {
        headers.insert(HeaderName::from_static("x-forwarded-for"), address);
    }
    let sent = upstream
        .client
        .request(parts.method, url)
        .headers(headers)
        .body(bytes)
        .send()
        .await;
    let Ok(upstream) = sent else {
        tracing::warn!("the sign-in host did not answer");
        return AppError(ApiError::Unavailable).into_response();
    };
    let mut response = Response::builder().status(
        StatusCode::from_u16(upstream.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY),
    );
    if let Some(headers) = response.headers_mut() {
        for name in &RETURN {
            for value in upstream.headers().get_all(name) {
                headers.append(name.clone(), value.clone());
            }
        }
        for value in upstream.headers().get_all(header::SET_COOKIE) {
            headers.append(header::SET_COOKIE, value.clone());
        }
    }
    let Ok(body) = upstream.bytes().await else {
        return AppError(ApiError::Unavailable).into_response();
    };
    response
        .body(Body::from(body))
        .unwrap_or_else(|_| AppError(ApiError::Internal).into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_sign_in_headers_travel_and_the_page_address_is_named() {
        let mut from = HeaderMap::new();
        from.insert(header::COOKIE, HeaderValue::from_static("a=b"));
        from.insert(header::HOST, HeaderValue::from_static("app.example.org"));
        from.insert(
            header::AUTHORIZATION,
            HeaderValue::from_static("Bearer secret"),
        );
        from.insert("x-forwarded-for", HeaderValue::from_static("6.6.6.6"));
        let out = forwarded(&from, true);
        assert!(out.contains_key(header::COOKIE));
        assert!(!out.contains_key(header::AUTHORIZATION));
        assert!(!out.contains_key("x-forwarded-for"));
        assert_eq!(out["x-forwarded-host"], "app.example.org");
        assert_eq!(out["x-forwarded-proto"], "https");
    }
}
