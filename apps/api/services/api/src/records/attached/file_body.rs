//! The body of a request that attaches a file: the file itself, as raw bytes.

use api_contract::ApiError;
use axum::{
    body::Bytes,
    extract::{FromRequest, Request},
    http::{HeaderMap, StatusCode, header},
};
use domain_institution::files::FILE_MAX_BYTES;

use crate::error::AppError;

/// The most bytes a request that attaches a file may carry: the file and a little more.
pub const FILE_BODY_LIMIT: usize = FILE_MAX_BYTES + 1024;

/// The whole body of a request as bytes, failing as a problem.
pub(in crate::records) struct RawBody(pub Bytes);

impl<S: Send + Sync> FromRequest<S> for RawBody {
    type Rejection = AppError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        Bytes::from_request(request, state)
            .await
            .map(Self)
            .map_err(|rejection| {
                AppError(if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE {
                    ApiError::TooLarge
                } else {
                    ApiError::invalid("That request could not be read.")
                })
            })
    }
}

pub(in crate::records) fn is_octet_stream(headers: &HeaderMap) -> bool {
    headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|t| {
            t.split(';')
                .next()
                .is_some_and(|base| base.trim().eq_ignore_ascii_case("application/octet-stream"))
        })
}
