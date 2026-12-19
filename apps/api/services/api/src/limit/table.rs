//! How often each kind of request may be made.
//!
//! The legacy API let every address make 600 requests a minute and gave the routes that guess at
//! secrets, send mail, walk a register or call a paid model less (`@Throttle`). This is that
//! table, written once, keyed by the route's path template as the router knows it. A route in the
//! table replaces the default for itself, as `@Throttle` did.

use axum::http::Method;

/// What a limit counts requests by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Counted {
    /// One count for each signed-in session, so the staff of one school behind one public address
    /// do not share a limit (`getTracker: perSession`). A request without a valid session is
    /// counted by its address, and is refused by the route's own guard anyway.
    Session,
    /// One count for each address.
    Address,
}

/// One limit: this many requests in a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limit {
    /// Requests allowed in a window.
    pub per_window: u32,
    /// What they are counted by.
    pub by: Counted,
}

/// Every request without a line of its own: 600 a minute for an address.
pub const DEFAULT: Limit = Limit {
    per_window: 600,
    by: Counted::Address,
};

const fn session(per_window: u32) -> Limit {
    Limit {
        per_window,
        by: Counted::Session,
    }
}

const fn address(per_window: u32) -> Limit {
    Limit {
        per_window,
        by: Counted::Address,
    }
}

/// The routes with a limit of their own: method, path template, limit.
pub const ROUTES: [(&str, &str, Limit); 21] = [
    ("GET", "/v1/search", session(60)),
    ("POST", "/v1/ai/threads/{id}/messages", session(20)),
    ("GET", "/v1/canteen/pupils", session(120)),
    ("POST", "/v1/canteen/orders", session(60)),
    ("POST", "/v1/canteen/topups", session(30)),
    ("GET", "/v1/cards/holders", session(120)),
    ("POST", "/v1/cards", session(60)),
    ("POST", "/v1/scans/verify", session(120)),
    ("GET", "/v1/certificate-checks/{code}", address(20)),
    ("POST", "/v1/data-records/exports/{dataset}", address(10)),
    (
        "POST",
        "/v1/data-records/restore-checks/{dataset}",
        address(10),
    ),
    ("POST", "/v1/gate/visits/arrive", session(10)),
    ("GET", "/v1/gate/pickup/lookup", session(60)),
    ("POST", "/v1/gate/pickup/release", session(30)),
    ("POST", "/v1/portal/messages", address(20)),
    ("POST", "/v1/portal/messages/{id}/messages", address(30)),
    ("POST", "/v1/portal-access/invitations", session(10)),
    ("POST", "/v1/workspace/invitations", session(10)),
    ("POST", "/v1/workspace/invitations/{id}/resend", session(10)),
    ("GET", "/v1/invitations/{token}", address(20)),
    ("POST", "/v1/invitations/{token}/accept", address(10)),
];

/// The probes a load balancer calls are never limited (`@SkipThrottle`).
const UNLIMITED: [&str; 2] = ["/health", "/ready"];

/// The limit for a request to `template` (the router's path template) with `method`, or `None`
/// when the request is never limited.
///
/// ```
/// use api::limit::{Counted, limit_for};
/// use axum::http::Method;
///
/// assert_eq!(limit_for(&Method::GET, "/health"), None);
/// let arrive = limit_for(&Method::POST, "/v1/gate/visits/arrive").unwrap();
/// assert_eq!((arrive.per_window, arrive.by), (10, Counted::Session));
/// assert_eq!(limit_for(&Method::GET, "/v1/students").unwrap().per_window, 600);
/// ```
#[must_use]
pub fn limit_for(method: &Method, template: &str) -> Option<Limit> {
    if UNLIMITED.contains(&template) {
        return None;
    }
    Some(
        ROUTES
            .iter()
            .find(|(m, path, _)| *m == method.as_str() && *path == template)
            .map_or(DEFAULT, |(_, _, limit)| *limit),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_route_of_its_own_replaces_the_default_for_itself_only() {
        let accept = limit_for(&Method::POST, "/v1/invitations/{token}/accept").unwrap();
        assert_eq!((accept.per_window, accept.by), (10, Counted::Address));
        // The same path with another method is an ordinary request.
        assert_eq!(limit_for(&Method::DELETE, "/v1/cards"), Some(DEFAULT));
        assert_eq!(limit_for(&Method::GET, "/v1/cards"), Some(DEFAULT));
    }

    #[test]
    fn every_listed_route_exists_in_the_published_api_and_is_listed_once() {
        let (_, document) = crate::app::build();
        let json = serde_json::to_value(&document).unwrap();
        let mut seen = std::collections::HashSet::new();
        for (method, path, _) in ROUTES {
            assert!(
                json["paths"][path][method.to_lowercase()].is_object(),
                "{method} {path} is limited but the API has no such route"
            );
            assert!(
                seen.insert((method, path)),
                "{method} {path} is listed twice"
            );
        }
    }

    #[test]
    fn the_probes_are_never_limited() {
        assert_eq!(limit_for(&Method::GET, "/ready"), None);
    }
}
