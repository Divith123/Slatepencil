//! A retried pay-run step returns what the first send did: the caller's `Idempotency-Key`, kept
//! with a fingerprint of what it asked for.

use api_contract::ApiError;
use axum::{
    Json,
    http::{HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
};
use domain_core::idempotency::{IdempotencyKey, payload_hash};
use serde::Serialize;
use serde_json::Value;
use sqlx::PgConnection;

use crate::error::AppError;

/// One keyed attempt: the key, the operation it was sent to and what it asked for.
pub(in crate::payroll) struct Attempt {
    key: IdempotencyKey,
    operation: &'static str,
    hash: String,
}

/// The attempt a request names with its `Idempotency-Key` header; `None` when it sent none.
///
/// # Errors
///
/// 400 for a key that is not in a usable form.
pub(in crate::payroll) fn attempt(
    headers: &HeaderMap,
    operation: &'static str,
    content: &Value,
) -> Result<Option<Attempt>, ApiError> {
    let Some(text) = headers.get("idempotency-key").and_then(|v| v.to_str().ok()) else {
        return Ok(None);
    };
    let key = IdempotencyKey::parse(text).map_err(|e| ApiError::invalid(e.to_string()))?;
    Ok(Some(Attempt {
        key,
        operation,
        hash: payload_hash(content),
    }))
}

/// The pay run an earlier send of this attempt produced, if there is one. Sends of one key wait
/// for each other here, so a second one finds the first one's run.
///
/// # Errors
///
/// 409 when the key was used for something else.
pub(in crate::payroll) async fn earlier(
    conn: &mut PgConnection,
    workspace: &str,
    attempt: &Attempt,
) -> Result<Option<String>, AppError> {
    sqlx::query("select pg_advisory_xact_lock(hashtext($1))")
        .bind(format!(
            "idem:{workspace}:{}:{}",
            attempt.operation,
            attempt.key.as_str()
        ))
        .execute(&mut *conn)
        .await?;
    let stored: Option<(String, String)> = sqlx::query_as(
        "select payload_hash, resource_id from idempotency_key
          where workspace_id = $1 and operation = $2 and key = $3 and expires_at > now()",
    )
    .bind(workspace)
    .bind(attempt.operation)
    .bind(attempt.key.as_str())
    .fetch_optional(conn)
    .await?;
    match stored {
        None => Ok(None),
        Some((hash, run)) if hash == attempt.hash => Ok(Some(run)),
        Some(_) => Err(ApiError::conflict(
            "idempotency-key-reused",
            "That request id was already used for a different payroll request. Send this one with a new id.",
        )
        .into()),
    }
}

/// Keeps the attempt with the run it produced, in the transaction that produced it.
///
/// # Errors
///
/// The database error.
pub(in crate::payroll) async fn remember(
    conn: &mut PgConnection,
    workspace: &str,
    attempt: &Attempt,
    run: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into idempotency_key (workspace_id, operation, key, payload_hash, resource_type, resource_id)
         values ($1, $2, $3, $4, 'pay_run', $5)
         on conflict (workspace_id, operation, key) do update
            set payload_hash = excluded.payload_hash, resource_id = excluded.resource_id,
                created_at = now(), expires_at = now() + interval '30 days'
          where idempotency_key.expires_at <= now()",
    )
    .bind(workspace)
    .bind(attempt.operation)
    .bind(attempt.key.as_str())
    .bind(&attempt.hash)
    .bind(run)
    .execute(conn)
    .await?;
    Ok(())
}

/// The answer to a send that had been answered before: 200 and the header that says so.
pub(in crate::payroll) fn replayed<T: Serialize>(body: T) -> Response {
    let mut response = (StatusCode::OK, Json(body)).into_response();
    response
        .headers_mut()
        .insert("idempotent-replay", HeaderValue::from_static("true"));
    response
}
