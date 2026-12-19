//! The hand-off to the sign-in library.
//!
//! Sign-in itself (passwords, one-time codes, passkeys, SSO) stays with the sign-in library. The
//! one thing this API answers is which sign-in options this deployment can finish, so the web app
//! shows no button that ends in a missing client id.

mod staffer;

use axum::{
    Json,
    extract::{Request, State},
    http::Uri,
    response::{IntoResponse, Response},
};
use serde::{Serialize, Serializer};
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

pub use staffer::Staffer;

use crate::{state::AppState, web};

/// The social sign-in providers that are set up on this deployment.
#[derive(Debug, Serialize, ToSchema, PartialEq, Eq)]
pub struct Social {
    /// Google.
    pub google: bool,
    /// Apple.
    pub apple: bool,
    /// Microsoft.
    pub microsoft: bool,
}

/// A sign-in method this deployment always offers: it is written as `true`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Always;

impl Serialize for Always {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_bool(true)
    }
}

/// The sign-in methods this deployment offers.
#[derive(Debug, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AuthMeta {
    /// Always on.
    #[schema(value_type = bool)]
    pub email_password: Always,
    /// Always on.
    #[schema(value_type = bool)]
    pub email_otp: Always,
    /// Always on.
    #[schema(value_type = bool)]
    pub passkey: Always,
    /// Always on.
    #[schema(value_type = bool)]
    pub two_factor: Always,
    /// Always on.
    #[schema(value_type = bool)]
    pub sso: Always,
    /// Which of the social providers have a client id and secret.
    pub social: Social,
}

/// A provider is on when both its client id and its secret are set (a lone one stops the legacy
/// process at start-up, so it never answers).
fn configured(get: &impl Fn(&str) -> Option<String>, name: &str) -> bool {
    let set = |suffix: &str| {
        get(&format!("{name}_{suffix}")).is_some_and(|value| !value.trim().is_empty())
    };
    set("CLIENT_ID") && set("CLIENT_SECRET")
}

/// What this deployment offers, judged from the environment `get` reads.
///
/// ```
/// use api::auth::{AuthMeta, meta_from};
///
/// let env = |name: &str| {
///     (name == "GOOGLE_CLIENT_ID" || name == "GOOGLE_CLIENT_SECRET").then(|| "x".to_owned())
/// };
/// let meta: AuthMeta = meta_from(env);
/// assert!(meta.social.google && !meta.social.apple);
/// assert_eq!(serde_json::to_value(&meta).unwrap()["emailPassword"], true);
/// ```
#[must_use]
pub fn meta_from(get: impl Fn(&str) -> Option<String>) -> AuthMeta {
    AuthMeta {
        email_password: Always,
        email_otp: Always,
        passkey: Always,
        two_factor: Always,
        sso: Always,
        social: Social {
            google: configured(&get, "GOOGLE"),
            apple: configured(&get, "APPLE"),
            microsoft: configured(&get, "MICROSOFT"),
        },
    }
}

/// Sign-in methods enabled on this deployment (public).
///
/// Public on purpose: the sign-in page asks before anyone is signed in, and the answer says
/// nothing about any institution or person.
#[utoipa::path(
    get,
    path = "/v1/meta/auth",
    tag = "auth",
    responses(
        (status = 200, body = AuthMeta),
        (status = 401, description = "Never returned: the route is public", body = api_contract::Problem, content_type = "application/problem+json"),
    )
)]
async fn auth_meta(State(state): State<AppState>, mut request: Request) -> Response {
    if state.web.auth.is_some() {
        // Read the enabled providers from the process that actually handles their callbacks.
        *request.uri_mut() = Uri::from_static("/api/meta/auth");
        return web::proxy::auth(State(state), request).await;
    }
    Json(meta_from(|name| std::env::var(name).ok())).into_response()
}

/// The auth routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(auth_meta))
}
