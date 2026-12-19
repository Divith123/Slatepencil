//! A caller's `Idempotency-Key` for a write that is not a payment: the key is remembered with the
//! fingerprint of what it asked for, so sending it again returns the first result and sending it with
//! different content is refused.

use api_contract::ApiError;
use domain_core::idempotency::IdempotencyKey;
use persistence::tenant::TenantTx;
use sqlx::{PgConnection, PgPool};

use crate::error::AppError;

/// What an earlier send of the same attempt left behind: the id of what it made.
///
/// # Errors
///
/// 409 `idempotency-key-reused` when the key was used for different content (`what` completes the
/// sentence).
pub(crate) async fn earlier_attempt(
    pool: &PgPool,
    workspace_id: &str,
    operation: &str,
    key: &IdempotencyKey,
    fingerprint: &str,
    what: &str,
) -> Result<Option<String>, AppError> {
    let mut tx = TenantTx::begin(pool, workspace_id).await?;
    let stored: Option<(String, String)> = sqlx::query_as(
        "select payload_hash, resource_id from idempotency_key
          where workspace_id = $1 and operation = $2 and key = $3 and expires_at > now()",
    )
    .bind(workspace_id)
    .bind(operation)
    .bind(key.as_str())
    .fetch_optional(&mut *tx.conn())
    .await?;
    match stored {
        Some((hash, resource)) if hash == fingerprint => Ok(Some(resource)),
        Some(_) => Err(ApiError::conflict(
            "idempotency-key-reused",
            format!("That request id was already used for a different {what}. Send this one with a new id."),
        )
        .into()),
        None => Ok(None),
    }
}

/// Remembers the key in the transaction that made the change.
pub(crate) async fn remember(
    conn: &mut PgConnection,
    workspace_id: &str,
    operation: &str,
    key: &IdempotencyKey,
    fingerprint: &str,
    resource: (&str, &str),
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into idempotency_key (workspace_id, operation, key, payload_hash, resource_type, resource_id)
         values ($1, $2, $3, $4, $5, $6)",
    )
    .bind(workspace_id)
    .bind(operation)
    .bind(key.as_str())
    .bind(fingerprint)
    .bind(resource.0)
    .bind(resource.1)
    .execute(conn)
    .await?;
    Ok(())
}
