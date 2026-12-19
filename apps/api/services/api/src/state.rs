//! What every handler can reach.

use std::sync::Arc;

use sqlx::PgPool;

use crate::{limit::Limiter, web::WebSettings};

/// Shared, cheap to clone.
#[derive(Clone)]
pub struct AppState {
    /// The database pool.
    pub pool: PgPool,
    /// The sign-in library's secret, to check cookie signatures.
    pub auth_secret: Arc<str>,
    /// Whether session cookies carry the `__Secure-` prefix.
    pub secure_cookies: bool,
    /// How often each caller may make each kind of request; `None` limits nothing.
    pub limiter: Option<Limiter>,
    /// The browser surface: pages, sign-in proxy and origin defence.
    pub web: Arc<WebSettings>,
}

impl AppState {
    /// State over a pool and the cookie settings.
    #[must_use]
    pub fn new(pool: PgPool, auth_secret: &str, secure_cookies: bool) -> Self {
        Self {
            pool,
            auth_secret: Arc::from(auth_secret),
            secure_cookies,
            limiter: None,
            web: Arc::new(WebSettings::default()),
        }
    }

    /// The same state serving the browser surface as configured.
    #[must_use]
    pub fn with_web(mut self, web: WebSettings) -> Self {
        self.web = Arc::new(web);
        self
    }

    /// The same state with rate limits switched on.
    #[must_use]
    pub fn with_limiter(mut self, limiter: Limiter) -> Self {
        self.limiter = Some(limiter);
        self
    }
}
