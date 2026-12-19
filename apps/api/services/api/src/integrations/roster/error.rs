//! Answering the roster's errors the way `OneRoster` does (`imsx_codeMajor`, `imsx_description`) so
//! an integration written to the standard can read them. A failure that is not the caller's
//! (the database) is answered as everywhere else.

use api_contract::ApiError;
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

use crate::error::AppError;

/// Why a roster request failed.
#[derive(Debug)]
pub(crate) struct RosterError(pub AppError);

impl<E: Into<AppError>> From<E> for RosterError {
    fn from(error: E) -> Self {
        Self(error.into())
    }
}

fn minor(status: u16) -> &'static str {
    match status {
        400 => "invalid_data",
        401 => "unauthorisedrequest",
        403 => "forbidden",
        404 => "unknownobject",
        _ => "internal_server_error",
    }
}

impl IntoResponse for RosterError {
    fn into_response(self) -> Response {
        let error = self.0.0;
        let status = error.status();
        if !(400..=404).contains(&status) || status == 402 {
            return AppError(error).into_response();
        }
        let words = match &error {
            ApiError::Invalid { detail } => detail.clone(),
            other => other.to_string(),
        };
        let body = json!({
            "imsx_codeMajor": "failure",
            "imsx_severity": "error",
            "imsx_description": words,
            "imsx_CodeMinor": {
                "imsx_codeMinorField": [{
                    "imsx_codeMinorFieldName": "TargetEndSystem",
                    "imsx_codeMinorFieldValue": minor(status),
                }]
            }
        });
        (
            StatusCode::from_u16(status).unwrap_or(StatusCode::BAD_REQUEST),
            Json(body),
        )
            .into_response()
    }
}

/// The answer for an id nothing has.
pub(super) fn nothing_there() -> RosterError {
    RosterError(ApiError::not_found("There is nothing with that sourcedId.").into())
}
