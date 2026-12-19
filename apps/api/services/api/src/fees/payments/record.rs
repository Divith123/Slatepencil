//! Recording a payment: the one place money enters a student's account.
//!
//! Everything in [`write`] happens in **one** transaction bound to the caller's workspace: the
//! student's charges are locked, the payment is allocated oldest-due-first, the receipt number is
//! taken from the workspace's counter, the payment and its lines are written, the idempotency key
//! is recorded, the student's timeline gets its entry (the audit), and the `payment.recorded`
//! announcement joins the outbox. Either all of it is visible or none of it is. Nothing outside
//! the database is called while the transaction is open.
//!
//! The legacy endpoint wrote the timeline entry and queued the webhook *after* the commit, outside
//! the transaction, and swallowed failures of both; a crash in between lost them for money that
//! had been taken.

use api_contract::ApiError;
use domain_core::{
    money::{format_money, receipt_label},
    text::escape_braces,
};
use persistence::tenant::TenantTx;
use sqlx::PgPool;
use uuid::Uuid;

use crate::fees::{
    payments::receipt::{self, Receipt},
    payments::steps::{
        Plan, audit_and_announce, find_payer, insert_payment, lock_and_read_charges,
        payable_charges, settings,
    },
    request::input::PaymentInput,
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Access,
};

const OPERATION: &str = "fees.payment.record";

/// What recording a payment did.
#[derive(Debug)]
pub(in crate::fees) struct Recorded {
    /// The receipt.
    pub(in crate::fees) receipt: Receipt,
    /// `true` when this was a retry of an attempt that had already landed.
    pub(in crate::fees) replay: bool,
}

/// Why [`write`] stopped. A database error is kept raw so a unique violation (two sends of one
/// attempt meeting at an index) can be told apart from a failure.
enum WriteError {
    Api(ApiError),
    Db(sqlx::Error),
}

impl From<sqlx::Error> for WriteError {
    fn from(error: sqlx::Error) -> Self {
        Self::Db(error)
    }
}

impl From<ApiError> for WriteError {
    fn from(error: ApiError) -> Self {
        Self::Api(error)
    }
}

impl From<AppError> for WriteError {
    fn from(error: AppError) -> Self {
        Self::Api(error.0)
    }
}

/// The payment an earlier send of the same attempt wrote, if there is one.
///
/// Sending a key again with different content is not a retry: it is refused.
async fn earlier_attempt(
    pool: &PgPool,
    access: &Access,
    input: &PaymentInput,
) -> Result<Option<String>, AppError> {
    let Some(key) = &input.key else {
        return Ok(None);
    };
    let mut tx = TenantTx::begin(pool, &access.workspace_id).await?;
    let stored: Option<(String, String)> = sqlx::query_as(
        "select payload_hash, resource_id from idempotency_key
          where workspace_id = $1 and operation = $2 and key = $3 and expires_at > now()",
    )
    .bind(&access.workspace_id)
    .bind(OPERATION)
    .bind(key.as_str())
    .fetch_optional(&mut *tx.conn())
    .await?;
    if let Some((hash, payment_id)) = stored {
        if hash == input.fingerprint() {
            return Ok(Some(payment_id));
        }
        return Err(ApiError::conflict(
            "idempotency-key-reused",
            "That request id was already used for a different payment. Send this one with a new id.",
        )
        .into());
    }
    // A payment the legacy API wrote under this id before the endpoint moved: its content was never
    // fingerprinted, so it can only be treated as the same attempt.
    Ok(sqlx::query_scalar(
        "select id from fee_payment where workspace_id = $1 and client_request_id = $2",
    )
    .bind(&access.workspace_id)
    .bind(key.as_str())
    .fetch_optional(&mut *tx.conn())
    .await?)
}

async fn replay(pool: &PgPool, access: &Access, id: &str) -> Result<Recorded, AppError> {
    let mut tx = TenantTx::begin(pool, &access.workspace_id).await?;
    let receipt = receipt::load(tx.conn(), &access.workspace_id, id)
        .await?
        .ok_or(ApiError::Internal)?;
    Ok(Recorded {
        receipt,
        replay: true,
    })
}

/// Records a payment.
///
/// # Errors
///
/// 400 for a rule the caller can fix (nothing due, more than is due, a date in the future), 404 for a
/// student of another workspace, 409 when the idempotency key was used for different content.
pub(in crate::fees) async fn record(
    pool: &PgPool,
    access: &Access,
    input: &PaymentInput,
) -> Result<Recorded, AppError> {
    if let Some(id) = earlier_attempt(pool, access, input).await? {
        return replay(pool, access, &id).await;
    }
    match write(pool, access, input).await {
        Ok(done) => Ok(done),
        Err(WriteError::Api(error)) => Err(error.into()),
        Err(WriteError::Db(error)) => {
            if is_unique_violation(&error)
                && let Some(id) = earlier_attempt(pool, access, input).await?
            {
                return replay(pool, access, &id).await;
            }
            Err(error.into())
        }
    }
}

pub(in crate::fees) fn summary(amount: i64, currency: &str, method: &str, number: i32) -> String {
    format!(
        "received {} by {} (receipt {})",
        escape_braces(&format_money(amount, currency)),
        escape_braces(&method.replacen('-', " ", 1)),
        escape_braces(&receipt_label(i64::from(number))),
    )
}

async fn write(
    pool: &PgPool,
    access: &Access,
    input: &PaymentInput,
) -> Result<Recorded, WriteError> {
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(pool, workspace).await?;
    let conn = tx.conn();

    let (currency, today) = settings(conn, workspace).await?;
    let paid_on = input.paid_on.clone().unwrap_or(today.clone());
    if paid_on > today {
        return Err(ApiError::invalid("The payment date cannot be in the future.").into());
    }
    let payer = find_payer(conn, workspace, &input.student_id)
        .await?
        .ok_or_else(|| ApiError::not_found("That {person} was not found."))?;
    let open = payable_charges(
        lock_and_read_charges(conn, workspace, &input.student_id).await?,
        input,
    )?;

    // Numbers come from a per-workspace counter inside this transaction, so they are never skipped or repeated.
    let number: i32 = sqlx::query_scalar(
        "insert into fee_receipt_counter (workspace_id, last) values ($1, 1)
         on conflict (workspace_id) do update set last = fee_receipt_counter.last + 1
         returning last",
    )
    .bind(workspace)
    .fetch_one(&mut *conn)
    .await?;

    let id = Uuid::new_v4().to_string();
    let plan = Plan {
        id: &id,
        number,
        paid_on: &paid_on,
        payer: &payer,
        open: &open,
    };
    insert_payment(conn, access, input, &plan).await?;
    if let Some(key) = &input.key {
        sqlx::query(
            "insert into idempotency_key (workspace_id, operation, key, payload_hash, resource_type, resource_id)
             values ($1, $2, $3, $4, 'fee_payment', $5)",
        )
        .bind(workspace)
        .bind(OPERATION)
        .bind(key.as_str())
        .bind(input.fingerprint())
        .bind(&id)
        .execute(&mut *conn)
        .await?;
    }
    audit_and_announce(conn, access, input, &plan, &currency).await?;

    let receipt = receipt::load(conn, workspace, &id)
        .await?
        .ok_or(ApiError::Internal)?;
    crate::ledger::payment_recorded(conn, access, &id).await?;
    tx.commit().await?;
    Ok(Recorded {
        receipt,
        replay: false,
    })
}

#[cfg(test)]
mod tests {
    use super::summary;

    #[test]
    fn the_timeline_line_reads_like_the_legacy_one() {
        assert_eq!(
            summary(150_050, "USD", "bank-transfer", 42),
            "received $1,500.50 by bank transfer (receipt R-0042)"
        );
        assert_eq!(
            summary(500, "INR", "cash", 1),
            "received ₹5.00 by cash (receipt R-0001)"
        );
    }
}
