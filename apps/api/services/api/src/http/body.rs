//! A JSON request body that fails as a problem, not as plain text.

use api_contract::ApiError;
use axum::{
    body::Bytes,
    extract::{FromRequest, Request},
    http::StatusCode,
};
use serde_json::Value;

use crate::error::AppError;

/// The body of a request, as loose JSON. Each endpoint then reads the fields it expects with its own
/// messages, so a form can show what is wrong with *that* field instead of a parse error.
#[derive(Debug)]
pub struct JsonBody(pub Value);

impl<S: Send + Sync> FromRequest<S> for JsonBody {
    type Rejection = AppError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let json_type = request
            .headers()
            .get(axum::http::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|t| {
                t.trim_start()
                    .to_ascii_lowercase()
                    .starts_with("application/json")
                    || t.contains("+json")
            });
        let bytes = Bytes::from_request(request, state)
            .await
            .map_err(|rejection| {
                AppError(if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE {
                    ApiError::TooLarge
                } else {
                    ApiError::invalid("That request could not be read.")
                })
            })?;
        if bytes.iter().all(u8::is_ascii_whitespace) {
            return Ok(Self(Value::Object(serde_json::Map::new())));
        }
        if !json_type {
            return Err(AppError(ApiError::invalid(
                "Send the request as JSON (Content-Type: application/json).",
            )));
        }
        serde_json::from_slice(&bytes)
            .map(Self)
            .map_err(|_| AppError(ApiError::invalid("That request is not valid JSON.")))
    }
}

#[cfg(test)]
mod tests {
    use axum::{body::Body, http::Request};

    use super::*;

    async fn read(content_type: Option<&str>, body: &str) -> Result<Value, u16> {
        let mut builder = Request::builder().method("POST").uri("/");
        if let Some(t) = content_type {
            builder = builder.header("content-type", t);
        }
        let request = builder.body(Body::from(body.to_owned())).unwrap();
        JsonBody::from_request(request, &())
            .await
            .map(|b| b.0)
            .map_err(|e| e.0.status())
    }

    #[tokio::test]
    async fn json_is_read_an_empty_body_is_an_empty_object_and_everything_else_is_a_400() {
        assert_eq!(
            read(Some("application/json"), r#"{"a":1}"#).await,
            Ok(serde_json::json!({"a": 1}))
        );
        assert_eq!(
            read(Some("application/json; charset=utf-8"), "[1]").await,
            Ok(serde_json::json!([1]))
        );
        assert_eq!(read(None, "").await, Ok(serde_json::json!({})));
        assert_eq!(
            read(Some("application/json"), "  \n").await,
            Ok(serde_json::json!({}))
        );
        assert_eq!(read(Some("application/json"), "{nope").await, Err(400));
        assert_eq!(read(Some("text/plain"), r#"{"a":1}"#).await, Err(400));
        assert_eq!(read(None, r#"{"a":1}"#).await, Err(400));
    }
}
