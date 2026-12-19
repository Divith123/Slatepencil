//! The same-origin browser surface: the single-page app's files, its security headers, the
//! cross-site request defence for cookie sessions, and the sign-in host behind `/api/auth`.
//!
//! The portal is served from the API's own origin so the session cookie never has to cross one.
//! Everything here is off unless it is configured.

pub mod csrf;
pub mod proxy;
pub mod spa;

use std::path::PathBuf;

/// What the browser surface is told at start-up.
#[derive(Debug, Clone, Default)]
pub struct WebSettings {
    /// The built single-page app (`SLATEPENCIL_WEB_DIST`); `None` serves no pages.
    pub dist: Option<PathBuf>,
    /// Private connection to the process that implements sign-in.
    pub auth: Option<proxy::AuthUpstream>,
    /// Origins besides the request's own that may send cookie-authenticated writes
    /// (`SLATEPENCIL_ALLOWED_ORIGINS`, comma separated, e.g. `https://app.example.org`).
    pub allowed_origins: Vec<String>,
    /// Whether the pages are served over HTTPS, which adds `upgrade-insecure-requests`
    /// (`SLATEPENCIL_SECURE_COOKIES`).
    pub https: bool,
}

/// An address that never leaves the API: these are answered by the API, never by a page.
pub(crate) fn is_service_path(path: &str) -> bool {
    let under = |root: &str| {
        path == root
            || path
                .strip_prefix(root)
                .is_some_and(|rest| rest.starts_with('/'))
    };
    ["/v1", "/ims", "/api", "/reference", "/health", "/ready"]
        .iter()
        .any(|root| under(root))
}

#[cfg(test)]
mod tests {
    use super::is_service_path;

    #[test]
    fn service_paths_are_not_pages() {
        for path in [
            "/v1/students",
            "/ims/x",
            "/api/auth/get-session",
            "/health",
            "/ready",
        ] {
            assert!(is_service_path(path), "{path}");
        }
        for path in ["/", "/login", "/students/123", "/assets/app.js", "/healthy"] {
            assert!(!is_service_path(path), "{path}");
        }
    }
}
