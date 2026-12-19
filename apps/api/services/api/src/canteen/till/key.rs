//! The request id a till or a screen chooses so an order or a top-up sent twice is taken once.
//!
//! The key is the `Idempotency-Key` header or the `clientRequestId` of the body. It is kept twice:
//! on the row it names (where a unique index lets only one request win a race, as the legacy API
//! did) and in `idempotency_key` with a fingerprint of what was asked, so the same key with other
//! content is refused instead of silently answered with the first request's result.

use api_contract::ApiError;
use axum::http::HeaderMap;
use domain_core::idempotency::{IdempotencyKey, payload_hash};
use serde_json::Value;
use sqlx::PgConnection;

/// The key in the `Idempotency-Key` header, which wins over the body's.
///
/// # Errors
///
/// 400 when the header is not a usable key.
pub(in crate::canteen) fn header_key(headers: &HeaderMap) -> Result<Option<String>, ApiError> {
    let Some(value) = headers.get("idempotency-key") else {
        return Ok(None);
    };
    let text = value
        .to_str()
        .map_err(|_| ApiError::invalid("That request id is not in a usable form."))?;
    IdempotencyKey::parse(text)
        .map(|key| Some(key.as_str().to_owned()))
        .map_err(|e| ApiError::invalid(e.to_string()))
}

/// What a key stood for before: the fingerprint of the request and the row it made.
pub(in crate::canteen) async fn recorded(
    conn: &mut PgConnection,
    workspace: &str,
    operation: &str,
    key: &str,
) -> Result<Option<(String, String)>, sqlx::Error> {
    sqlx::query_as(
        "select payload_hash, resource_id from idempotency_key
          where workspace_id = $1 and operation = $2 and key = $3 and expires_at > now()",
    )
    .bind(workspace)
    .bind(operation)
    .bind(key)
    .fetch_optional(conn)
    .await
}

/// Remembers what a key stood for, in the transaction that made the row.
pub(in crate::canteen) async fn remember(
    conn: &mut PgConnection,
    workspace: &str,
    operation: &str,
    key: &str,
    content: &Value,
    resource: (&str, &str),
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into idempotency_key (workspace_id, operation, key, payload_hash, resource_type, resource_id)
         values ($1, $2, $3, $4, $5, $6)",
    )
    .bind(workspace)
    .bind(operation)
    .bind(key)
    .bind(payload_hash(content))
    .bind(resource.0)
    .bind(resource.1)
    .execute(conn)
    .await?;
    Ok(())
}

/// The request id was used for something else.
pub(in crate::canteen) fn reused(what: &str) -> ApiError {
    ApiError::conflict(
        "idempotency-key-reused",
        format!("That request id was used for another {what}."),
    )
}
