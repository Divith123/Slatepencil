//! Errors as RFC 9457 problem details.
//!
//! Every failure the API returns is one [`Problem`]: a status, a short `title`, a `detail` a
//! person can read, a stable `code` a program can switch on, and the request's `traceId`. Nothing
//! about the database, the other tenants or the code leaks into any of them; unexpected failures
//! all say the same thing and carry only the trace id to look up in the logs.
//!
//! Two members exist only so the existing web client keeps working while the endpoints move over:
//! `message` (what the legacy API called `detail`) and `statusCode`. They are removed at cut-over.
//!
//! ```
//! use api_contract::ApiError;
//!
//! let problem = ApiError::not_found("That receipt was not found.").problem("trace-1");
//! assert_eq!(problem.status, 404);
//! assert_eq!(problem.code, "not-found");
//! assert_eq!(problem.message, problem.detail);
//! ```

use serde::Serialize;
use utoipa::ToSchema;

/// The media type of a problem response.
pub const MEDIA_TYPE: &str = "application/problem+json";

/// What went wrong, as the API says it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Problem {
    /// A URI naming the kind of problem; `about:blank` plus the status when nothing more specific.
    #[serde(rename = "type")]
    pub kind: String,
    /// A short, stable summary of the kind of problem.
    pub title: String,
    /// The HTTP status.
    pub status: u16,
    /// What happened, in words for the person looking at the screen.
    pub detail: String,
    /// A stable code for programs: `not-found`, `validation`, `idempotency-key-reused`.
    pub code: String,
    /// The request's trace id, to quote when asking for help.
    pub trace_id: String,
    /// Legacy name for `detail`; dropped at cut-over.
    pub message: String,
    /// Legacy name for `status`; dropped at cut-over.
    pub status_code: u16,
}

/// A failure of a request, before it is turned into a [`Problem`] and an HTTP response.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ApiError {
    /// 400: the request could not be understood or broke a rule the caller can fix.
    #[error("{detail}")]
    Invalid {
        /// Words for the person.
        detail: String,
    },
    /// 401: no valid session.
    #[error("{0}")]
    Unauthenticated(String),
    /// 403: signed in, not allowed.
    #[error("{0}")]
    Forbidden(String),
    /// 404: no such thing, or not yours (the two are indistinguishable on purpose).
    #[error("{0}")]
    NotFound(String),
    /// 409: the request conflicts with the current state.
    #[error("{detail}")]
    Conflict {
        /// A stable code such as `workspace-changed` or `idempotency-key-reused`.
        code: &'static str,
        /// Words for the person.
        detail: String,
    },
    /// 413: the request body is larger than any request to this API should be.
    #[error("That request is too large.")]
    TooLarge,
    /// 429: this caller has made the same kind of request too often.
    #[error("Too many requests. Try again in {retry_after} seconds.")]
    RateLimited {
        /// Whole seconds until the count starts again (at least 1).
        retry_after: u64,
    },
    /// 500: something we did not expect. The cause is logged, never returned.
    #[error("internal error")]
    Internal,
    /// 503: a dependency (the database) is not answering.
    #[error("unavailable")]
    Unavailable,
}

impl ApiError {
    /// A 400.
    #[must_use]
    pub fn invalid(detail: impl Into<String>) -> Self {
        Self::Invalid {
            detail: detail.into(),
        }
    }

    /// A 404.
    #[must_use]
    pub fn not_found(detail: impl Into<String>) -> Self {
        Self::NotFound(detail.into())
    }

    /// A 409.
    #[must_use]
    pub fn conflict(code: &'static str, detail: impl Into<String>) -> Self {
        Self::Conflict {
            code,
            detail: detail.into(),
        }
    }

    /// The HTTP status.
    #[must_use]
    pub const fn status(&self) -> u16 {
        match self {
            Self::Invalid { .. } => 400,
            Self::Unauthenticated(_) => 401,
            Self::Forbidden(_) => 403,
            Self::NotFound(_) => 404,
            Self::Conflict { .. } => 409,
            Self::TooLarge => 413,
            Self::RateLimited { .. } => 429,
            Self::Internal => 500,
            Self::Unavailable => 503,
        }
    }

    /// The stable code.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Invalid { .. } => "validation",
            Self::Unauthenticated(_) => "unauthenticated",
            Self::Forbidden(_) => "forbidden",
            Self::NotFound(_) => "not-found",
            Self::Conflict { code, .. } => code,
            Self::TooLarge => "payload-too-large",
            Self::RateLimited { .. } => "rate-limited",
            Self::Internal => "internal",
            Self::Unavailable => "unavailable",
        }
    }

    const fn title(&self) -> &'static str {
        match self {
            Self::Invalid { .. } => "Bad Request",
            Self::Unauthenticated(_) => "Unauthorized",
            Self::Forbidden(_) => "Forbidden",
            Self::NotFound(_) => "Not Found",
            Self::Conflict { .. } => "Conflict",
            Self::TooLarge => "Payload Too Large",
            Self::RateLimited { .. } => "Too Many Requests",
            Self::Internal => "Internal Server Error",
            Self::Unavailable => "Service Unavailable",
        }
    }

    /// The problem to send for this failure, tagged with the request's trace id.
    #[must_use]
    pub fn problem(&self, trace_id: &str) -> Problem {
        let detail = match self {
            Self::Internal => "Something went wrong on our side. Try again in a moment.".to_owned(),
            Self::Unavailable => "The service is busy. Try again in a moment.".to_owned(),
            other => other.to_string(),
        };
        Problem {
            kind: "about:blank".to_owned(),
            title: self.title().to_owned(),
            status: self.status(),
            message: detail.clone(),
            detail,
            code: self.code().to_owned(),
            trace_id: trace_id.to_owned(),
            status_code: self.status(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_failure_has_one_status_and_a_stable_code() {
        let cases = [
            (ApiError::invalid("x"), 400, "validation"),
            (
                ApiError::Unauthenticated("x".into()),
                401,
                "unauthenticated",
            ),
            (ApiError::Forbidden("x".into()), 403, "forbidden"),
            (ApiError::not_found("x"), 404, "not-found"),
            (
                ApiError::conflict("workspace-changed", "x"),
                409,
                "workspace-changed",
            ),
            (ApiError::TooLarge, 413, "payload-too-large"),
            (
                ApiError::RateLimited { retry_after: 7 },
                429,
                "rate-limited",
            ),
            (ApiError::Internal, 500, "internal"),
            (ApiError::Unavailable, 503, "unavailable"),
        ];
        for (error, status, code) in cases {
            let p = error.problem("t");
            assert_eq!(
                (p.status, p.status_code, p.code.as_str()),
                (status, status, code)
            );
            assert_eq!(p.trace_id, "t");
        }
    }

    #[test]
    fn a_refused_caller_is_told_how_long_to_wait() {
        let p = ApiError::RateLimited { retry_after: 7 }.problem("t");
        assert_eq!(p.detail, "Too many requests. Try again in 7 seconds.");
    }

    #[test]
    fn unexpected_failures_never_carry_their_cause() {
        let p = ApiError::Internal.problem("t");
        assert!(!p.detail.contains("sql") && !p.detail.contains("postgres"));
        assert_eq!(p.message, p.detail);
    }

    #[test]
    fn serialises_the_rfc_9457_members_in_camel_case() {
        let json = serde_json::to_value(ApiError::not_found("Nope.").problem("abc")).unwrap();
        assert_eq!(json["type"], "about:blank");
        assert_eq!(json["title"], "Not Found");
        assert_eq!(json["status"], 404);
        assert_eq!(json["detail"], "Nope.");
        assert_eq!(json["traceId"], "abc");
        assert_eq!(json["statusCode"], 404);
    }
}
