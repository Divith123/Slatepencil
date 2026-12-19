//! Rate limits: how often one caller may make each kind of request.
//!
//! Reproduces the legacy throttler (`@nestjs/throttler`): a count for each (route, caller) in a
//! fixed 60-second window, 600 requests a minute by default, and a stricter limit for the routes
//! that guess at secrets, send mail, walk a register or call a paid model. A caller over the limit
//! is answered 429 with `Retry-After` before the handler runs.
//!
//! The counts live in this process. With several instances behind a balancer each keeps its own,
//! so the effective limit is the table's number times the instances; the legacy shared its counts
//! through Redis. The security-sensitive limits (guessing a gate pass, an invitation link or a
//! certificate code) are small enough that this still stops guessing, and a shared store can
//! replace [`Limiter`] without touching a handler.

mod caller;
mod table;
mod window;

use std::{
    net::{IpAddr, SocketAddr},
    sync::{Arc, Mutex},
    time::Instant,
};

use api_contract::ApiError;
use authz::cookie::session_token;
use axum::{
    extract::{ConnectInfo, MatchedPath, Request, State},
    middleware::Next,
    response::{IntoResponse, Response},
};
use sha2::{Digest, Sha256};

pub use caller::Proxies;
pub use table::{Counted, DEFAULT, Limit, ROUTES, limit_for};
pub use window::{MOST_COUNTERS, WINDOW, Windows};

use crate::{error::AppError, state::AppState};

/// The counts, shared by every request this process answers.
#[derive(Debug, Clone)]
pub struct Limiter {
    windows: Arc<Mutex<Windows>>,
    proxies: Arc<Proxies>,
}

impl Limiter {
    pub(crate) fn client(&self, peer: Option<IpAddr>, forwarded: Option<&str>) -> Option<IpAddr> {
        self.proxies.client(peer, forwarded)
    }

    /// A limiter that trusts `proxies` to say where a request came from.
    #[must_use]
    pub fn new(proxies: Proxies) -> Self {
        Self {
            windows: Arc::new(Mutex::new(Windows::new(MOST_COUNTERS, Instant::now()))),
            proxies: Arc::new(proxies),
        }
    }

    /// Counts a request and says whether it may proceed.
    ///
    /// # Errors
    ///
    /// [`ApiError::RateLimited`] with the seconds left in the window.
    pub fn check(&self, route: &str, who: &str, limit: Limit) -> Result<(), ApiError> {
        let mut windows = self
            .windows
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        windows
            .hit(route, who, limit.per_window, Instant::now())
            .map_err(|wait| ApiError::RateLimited {
                retry_after: wait.as_secs().saturating_add(1),
            })
    }
}

/// `session:<digest>` for a request with a validly signed session cookie, else `ip:<address>`.
/// The cookie is only trusted as a key after its signature checks out, so a made-up cookie cannot
/// buy a request a count of its own.
fn tracker(state: &AppState, request: &Request, by: Counted, ip: Option<IpAddr>) -> String {
    let address = ip.map_or_else(|| "unknown".to_owned(), |ip| ip.to_string());
    if by == Counted::Session {
        let cookie = request
            .headers()
            .get(axum::http::header::COOKIE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default();
        if let Some(token) = session_token(cookie, &state.auth_secret, state.secure_cookies) {
            return format!("session:{}", hex::encode(Sha256::digest(token.as_bytes())));
        }
    }
    format!("ip:{address}")
}

/// Answers 429 before the handler when the caller has made too many requests of this kind.
pub async fn layer(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let Some(limiter) = state.limiter.clone() else {
        return next.run(request).await;
    };
    let template = request
        .extensions()
        .get::<MatchedPath>()
        .map(|p| p.as_str().to_owned());
    // A path no route matches is answered 404 by the fallback and is not worth a count.
    let Some(template) = template else {
        return next.run(request).await;
    };
    let Some(limit) = limit_for(request.method(), &template) else {
        return next.run(request).await;
    };
    let peer = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ConnectInfo(addr)| addr.ip());
    let forwarded = request
        .headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok());
    let ip = limiter.client(peer, forwarded);
    let who = tracker(&state, &request, limit.by, ip);
    let route = format!("{} {template}", request.method());
    match limiter.check(&route, &who, limit) {
        Ok(()) => next.run(request).await,
        Err(refused) => AppError(refused).into_response(),
    }
}
