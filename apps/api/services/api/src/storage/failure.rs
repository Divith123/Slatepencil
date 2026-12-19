//! The answers the shared error type has no variant for: 410, 413 with its own words, 422, 502 and
//! 503 with a reason. Every one is still an RFC 9457 problem with the request's trace id.

use api_contract::{Problem, problem::MEDIA_TYPE};
use axum::{
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};

use crate::{error::AppError, shared::trace};

/// Why a request failed: an ordinary problem, or one of the statuses [`ApiError`](api_contract::ApiError) lacks.
#[derive(Debug)]
pub enum Failure {
    /// Any problem the shared error type can say.
    App(AppError),
    /// A status of its own.
    Status {
        /// The HTTP status.
        status: u16,
        /// The stable code.
        code: &'static str,
        /// The short title of the status.
        title: &'static str,
        /// Words for the person.
        detail: String,
    },
}

impl<E: Into<AppError>> From<E> for Failure {
    fn from(error: E) -> Self {
        Self::App(error.into())
    }
}

impl Failure {
    /// 410: it was here and is gone.
    #[must_use]
    pub fn gone(detail: impl Into<String>) -> Self {
        Self::Status {
            status: 410,
            code: "gone",
            title: "Gone",
            detail: detail.into(),
        }
    }

    /// 413 with the legacy's own sentence.
    #[must_use]
    pub fn too_large(detail: impl Into<String>) -> Self {
        Self::Status {
            status: 413,
            code: "payload-too-large",
            title: "Payload Too Large",
            detail: detail.into(),
        }
    }

    /// 422: the request is well formed and cannot be done.
    #[must_use]
    pub fn unprocessable(detail: impl Into<String>) -> Self {
        Self::Status {
            status: 422,
            code: "unprocessable",
            title: "Unprocessable Entity",
            detail: detail.into(),
        }
    }

    /// 502: a service this one calls refused or failed.
    #[must_use]
    pub fn bad_gateway(detail: impl Into<String>) -> Self {
        Self::Status {
            status: 502,
            code: "bad-gateway",
            title: "Bad Gateway",
            detail: detail.into(),
        }
    }

    /// 500 with a sentence the person can read: a failure of ours that says what to do.
    #[must_use]
    pub fn failed(detail: impl Into<String>) -> Self {
        Self::Status {
            status: 500,
            code: "internal",
            title: "Internal Server Error",
            detail: detail.into(),
        }
    }

    /// 503 with the reason: something this installation has not been set up with.
    #[must_use]
    pub fn not_set_up(detail: impl Into<String>) -> Self {
        Self::Status {
            status: 503,
            code: "not-set-up",
            title: "Service Unavailable",
            detail: detail.into(),
        }
    }
}

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        match self {
            Self::App(error) => error.into_response(),
            Self::Status {
                status,
                code,
                title,
                detail,
            } => {
                let problem = Problem {
                    kind: "about:blank".to_owned(),
                    title: title.to_owned(),
                    status,
                    message: detail.clone(),
                    detail,
                    code: code.to_owned(),
                    trace_id: trace::current(),
                    status_code: status,
                };
                (
                    StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
                    [(header::CONTENT_TYPE, MEDIA_TYPE)],
                    serde_json::to_vec(&problem).unwrap_or_default(),
                )
                    .into_response()
            }
        }
    }
}
