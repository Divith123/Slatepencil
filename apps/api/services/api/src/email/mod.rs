//! Email delivery hooks.
//!
//! Mail is sent by the worker from the outbox, never from a request. The one route here is the
//! development stand-in for an inbox.

mod inbox;

use axum::{Json, extract::State};
use serde::Serialize;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

pub use inbox::{InboxMessage, latest_mail_to, remember_mail};

use crate::{
    error::AppError,
    http::{
        Params,
        pipe::{Kept, Prop, check, text},
        query_object,
    },
    state::AppState,
};
use api_contract::ApiError;
use serde_json::Value;

/// The latest message, or none.
#[derive(Debug, Serialize, ToSchema)]
pub struct DevMail {
    /// What the console driver would have sent, or `null`.
    pub message: Option<InboxMessage>,
}

static QUERY: [Prop; 1] = [text!("email", 254)];

/// The development inbox's query string (`DevMailQueryDto`).
fn query(params: &Value) -> Result<Kept, ApiError> {
    check(params, &QUERY)
}

/// The kept fields of the development inbox's query string, for the parity test against the
/// legacy pipe.
///
/// # Errors
///
/// The sentence of the parameter if it is wrong.
pub fn judged(params: &Value) -> Result<Value, ApiError> {
    query(params).map(Kept::into_value)
}

/// Whether the dev inbox may answer: not in production, and only while the console driver is the
/// one in use (`EMAIL_DRIVER`, `console` unless production says otherwise).
fn console_in_development(get: &impl Fn(&str) -> Option<String>) -> bool {
    let read = |name: &str| {
        get(name)
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty())
    };
    let production = read("NODE_ENV").as_deref() == Some("production");
    !production && read("EMAIL_DRIVER").is_none_or(|driver| driver == "console")
}

/// The answer for `email`, under the environment `get` reads.
///
/// # Errors
///
/// 400 for an address that is not text or is over 254 characters; 404 outside console-driver development
/// and without an address.
pub fn dev_mail_from(
    email: Option<&str>,
    get: &impl Fn(&str) -> Option<String>,
) -> Result<Option<InboxMessage>, ApiError> {
    match email {
        Some(address) if console_in_development(get) && !address.is_empty() => {
            Ok(latest_mail_to(address.trim()))
        }
        _ => Err(ApiError::not_found("Not found.")),
    }
}

/// Latest console-driver message for an address (development only).
///
/// Public on purpose and hard disabled in production and whenever a real mail driver is active, so
/// it can never expose delivered mail. This API never sends mail itself (the worker does), so the
/// inbox is empty here unless a development driver fills it.
#[utoipa::path(
    get,
    path = "/v1/meta/dev-mail",
    tag = "email",
    params(("email" = Option<String>, Query, description = "The recipient (at most 254 characters)")),
    responses(
        (status = 200, body = DevMail),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, description = "Never returned: the route is public", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "Not available outside console-driver development", body = api_contract::Problem, content_type = "application/problem+json"),
    )
)]
async fn read(State(_): State<AppState>, params: Params) -> Result<Json<DevMail>, AppError> {
    let kept = query(&query_object(&params))?;
    let message = dev_mail_from(kept.text("email"), &|name| std::env::var(name).ok())?;
    Ok(Json(DevMail { message }))
}

/// The email routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(read))
}
