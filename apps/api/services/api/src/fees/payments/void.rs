//! Cancelling a payment that was recorded by mistake. The receipt stays on file and its number is
//! not reused; the dues it settled come back.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_core::{
    money::{format_money, receipt_label},
    text::clean_text,
};
use persistence::tenant::TenantTx;
use serde_json::{Value, json};

use crate::fees::{
    ReceiptEnvelope,
    payments::receipt::{self, Receipt},
    payments::steps,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    fees::FeesDelete,
    http::{JsonBody, record_id},
    shared::activity::{self, Entry, esc},
    state::AppState,
};

const REASON_MAX: usize = 200;

fn reason_of(body: &Value) -> Result<String, ApiError> {
    match body.get("reason") {
        None | Some(Value::Null) => Ok(String::new()),
        Some(Value::String(s)) if s.trim().encode_utf16().count() > REASON_MAX => Err(
            ApiError::invalid("reason must be shorter than or equal to 200 characters"),
        ),
        Some(Value::String(s)) => Ok(clean_text(s, REASON_MAX)),
        Some(_) => Err(ApiError::invalid("reason must be a string")),
    }
}

/// Voids a payment.
///
/// # Errors
///
/// 400 without a reason of at least three characters, 404 for a receipt of another institution, 409
/// when it is already voided, matched against the bank, or has a refund on it.
pub(in crate::fees) async fn void_payment(
    state: &AppState,
    access: &Access,
    id: &str,
    body: &Value,
) -> Result<Receipt, AppError> {
    let reason = reason_of(body)?;
    if reason.chars().count() < 3 {
        return Err(ApiError::invalid("Say why this payment is being voided.").into());
    }
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();

    // The payment row is locked as refunds lock it, so a refund raised or decided at the same moment
    // either lands first (and this refuses) or waits for the void (and refuses itself).
    let current: Option<(bool, bool, i32, Option<String>, i64)> = sqlx::query_as(
        "select voided_at is not null, reconciled_at is not null, receipt_number, student_id, amount
           from fee_payment where id = $1 and workspace_id = $2 for update",
    )
    .bind(id)
    .bind(&access.workspace_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((voided, reconciled, number, student_id, amount)) = current else {
        return Err(ApiError::not_found("That receipt was not found.").into());
    };
    if voided {
        return Err(ApiError::conflict("already-voided", "This payment is already voided.").into());
    }
    if reconciled {
        return Err(ApiError::conflict(
            "reconciled",
            "Take it back out of the reconciled pile before voiding it.",
        )
        .into());
    }
    let held: i64 = sqlx::query_scalar("select count(*) from fee_refund where payment_id = $1 and status in ('pending', 'approved')")
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
    if held > 0 {
        return Err(ApiError::conflict(
            "has-refund",
            "This receipt has a refund on it; settle the refund first.",
        )
        .into());
    }

    sqlx::query("update fee_payment set voided_at = now() at time zone 'utc', voided_by_name = $2, void_reason = $3, updated_at = now() at time zone 'utc' where id = $1")
        .bind(id)
        .bind(&access.user.name)
        .bind(&reason)
        .execute(&mut *conn)
        .await?;

    if let Some(student) = student_id {
        let (currency, _) = steps::settings(conn, &access.workspace_id).await?;
        activity::log(
            conn,
            access,
            &Entry {
                target_type: "student",
                target_id: &student,
                kind: "fee.voided",
                summary: format!(
                    "voided receipt {} of {}: {}",
                    esc(&receipt_label(i64::from(number))),
                    esc(&format_money(amount, &currency)),
                    esc(&reason)
                ),
                details: json!({"paymentId": id, "amount": amount}),
            },
        )
        .await?;
    }
    let receipt = receipt::load(conn, &access.workspace_id, id)
        .await?
        .ok_or(ApiError::Internal)?;
    crate::ledger::payment_voided(conn, access, id).await?;
    tx.commit().await?;
    Ok(receipt)
}

/// Cancel a payment recorded by mistake; the receipt stays on file.
#[utoipa::path(
    post,
    path = "/v1/fees/payments/{id}/void",
    tag = "fees",
    params(("id" = String, Path, description = "The payment id")),
    request_body(content = Value, description = "reason: why, at least three characters"),
    responses(
        (status = 200, description = "Voided", body = ReceiptEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Already voided, matched against the bank, or has a refund", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::fees) async fn handler(
    State(state): State<AppState>,
    access: Permitted<FeesDelete>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<ReceiptEnvelope>, AppError> {
    record_id(&id)?;
    Ok(Json(ReceiptEnvelope {
        receipt: void_payment(&state, &access, &id, &body).await?,
    }))
}
