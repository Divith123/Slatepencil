//! Turning a failure into a response.

use api_contract::{ApiError, problem::MEDIA_TYPE};
use axum::{
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};

use crate::shared::trace;

/// A request failed. Wraps [`ApiError`] so it can be returned from a handler.
#[derive(Debug)]
pub struct AppError(pub ApiError);

impl From<ApiError> for AppError {
    fn from(error: ApiError) -> Self {
        Self(error)
    }
}

impl From<authz::policy::Denied> for AppError {
    fn from(denied: authz::policy::Denied) -> Self {
        use authz::policy::Denied;
        Self(match &denied {
            Denied::SignedOut => ApiError::Unauthenticated(denied.to_string()),
            Denied::NoWorkspace => ApiError::not_found(denied.to_string()),
            Denied::WorkspaceChanged => ApiError::conflict("workspace-changed", denied.to_string()),
            Denied::Forbidden { .. } | Denied::StaffOnly => ApiError::Forbidden(denied.to_string()),
        })
    }
}

/// The answer for a constraint the database enforced, in the legacy exception filter's words
/// (`all-exceptions.filter.ts`), so a race or a missed check is a 4xx the screen can show.
fn constraint_answer(error: &sqlx::Error) -> Option<ApiError> {
    let code = error.as_database_error()?.code()?;
    Some(match code.as_ref() {
        "53300" => ApiError::Unavailable,
        "23505" => ApiError::conflict("already-exists", "That already exists."),
        "23503" => ApiError::conflict(
            "still-in-use",
            "That is still in use, or something it points to is gone.",
        ),
        "23514" => ApiError::invalid("Those values are not allowed."),
        "23502" => ApiError::invalid("A required value is missing."),
        "22P02" => ApiError::invalid("That value is not in the right form."),
        _ => return None,
    })
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        // The database's own words stay in the log. The caller gets a fixed sentence and the trace id.
        tracing::error!(trace_id = %trace::current(), %error, "database error");
        if let Some(answer) = constraint_answer(&error) {
            return Self(answer);
        }
        Self(match error {
            sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) => {
                ApiError::Unavailable
            }
            _ => ApiError::Internal,
        })
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let problem = self.0.problem(&trace::current());
        let status =
            StatusCode::from_u16(problem.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        let body = serde_json::to_vec(&problem).unwrap_or_default();
        let mut response = (status, [(header::CONTENT_TYPE, MEDIA_TYPE)], body).into_response();
        if let ApiError::RateLimited { retry_after } = self.0
            && let Ok(seconds) = header::HeaderValue::from_str(&retry_after.to_string())
        {
            response.headers_mut().insert(header::RETRY_AFTER, seconds);
        }
        response
    }
}

/// Whether a database error is a unique-constraint violation (SQLSTATE 23505).
#[must_use]
pub fn is_unique_violation(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .is_some_and(|e| e.code().as_deref() == Some("23505"))
}

#[cfg(test)]
mod tests {
    use super::*;

    use axum::body::to_bytes;

    async fn answer(error: AppError) -> (u16, serde_json::Value) {
        let response = error.into_response();
        let status = response.status().as_u16();
        let bytes = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    #[tokio::test]
    async fn a_busy_database_is_503_and_any_other_database_failure_is_500_with_a_fixed_sentence() {
        let (status, body) = answer(sqlx::Error::PoolTimedOut.into()).await;
        assert_eq!((status, body["code"].as_str()), (503, Some("unavailable")));
        let (status, body) = answer(sqlx::Error::RowNotFound.into()).await;
        assert_eq!((status, body["code"].as_str()), (500, Some("internal")));
        assert!(!body.to_string().contains("RowNotFound") && !body.to_string().contains("no rows"));
    }

    #[tokio::test]
    async fn each_denial_keeps_its_status() {
        use authz::policy::Denied;
        for (denied, status, code) in [
            (Denied::SignedOut, 401, "unauthenticated"),
            (Denied::NoWorkspace, 404, "not-found"),
            (Denied::WorkspaceChanged, 409, "workspace-changed"),
            (Denied::StaffOnly, 403, "forbidden"),
            (
                Denied::Forbidden {
                    role: "Teacher".into(),
                },
                403,
                "forbidden",
            ),
        ] {
            let (got, body) = answer(denied.into()).await;
            assert_eq!((got, body["code"].as_str()), (status, Some(code)));
        }
    }
}
