//! Matching receipts against the bank, a deposit or the till count, and the figure that module is
//! judged on: how much of this week's money is still waiting to be matched.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_core::{money::receipt_label, text::clean_text};
use domain_finance::fees::week_bounds;
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::{Value, json};
use utoipa::ToSchema;

use crate::fees::{
    FeesEdit, FeesView, ReceiptEnvelope,
    payments::receipt::{self, Receipt},
    payments::steps,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, record_id},
    shared::activity::{self, Entry, esc},
    state::AppState,
};

const REFERENCE_MAX: usize = 80;

fn reference_of(body: &Value) -> Result<String, ApiError> {
    match body.get("reference") {
        None | Some(Value::Null) => Ok(String::new()),
        Some(Value::String(s)) if s.trim().encode_utf16().count() > REFERENCE_MAX => {
            Err(ApiError::invalid("Keep the reference under 80 characters."))
        }
        Some(Value::String(s)) => Ok(clean_text(s, REFERENCE_MAX)),
        Some(_) => Err(ApiError::invalid("reference must be a string")),
    }
}

/// Marks a receipt as matched. The reference is what it was matched against; nothing about the
/// payment itself changes.
pub(in crate::fees) async fn reconcile(
    state: &AppState,
    access: &Access,
    id: &str,
    body: &Value,
) -> Result<Receipt, AppError> {
    let reference = reference_of(body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();

    let current: Option<(bool, bool, i32, Option<String>)> = sqlx::query_as(
        "select voided_at is not null, reconciled_at is not null, receipt_number, student_id
           from fee_payment where id = $1 and workspace_id = $2 for update",
    )
    .bind(id)
    .bind(&access.workspace_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((voided, reconciled, number, student)) = current else {
        return Err(ApiError::not_found("That receipt was not found.").into());
    };
    if voided {
        return Err(ApiError::conflict("voided", "A voided receipt is not reconciled.").into());
    }
    if reconciled {
        return Err(ApiError::conflict("reconciled", "This receipt is already reconciled.").into());
    }
    sqlx::query(
        "update fee_payment set reconciled_at = now() at time zone 'utc', reconciled_by_id = $2,
                reconciled_by_name = $3, reconcile_reference = $4, updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(id)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .bind(&reference)
    .execute(&mut *conn)
    .await?;

    if let Some(student) = student {
        let label = esc(&receipt_label(i64::from(number)));
        let summary = if reference.is_empty() {
            format!("matched receipt {label} against the bank")
        } else {
            format!("matched receipt {label} against {}", esc(&reference))
        };
        activity::log(
            conn,
            access,
            &Entry {
                target_type: "student",
                target_id: &student,
                kind: "fee.reconciled",
                summary,
                details: json!({"paymentId": id}),
            },
        )
        .await?;
    }
    let receipt = receipt::load(conn, &access.workspace_id, id)
        .await?
        .ok_or(ApiError::Internal)?;
    tx.commit().await?;
    Ok(receipt)
}

/// Takes a receipt back out of the matched pile, for a match made against the wrong line. Asking
/// again for one that is already out changes nothing.
pub(in crate::fees) async fn unreconcile(
    state: &AppState,
    access: &Access,
    id: &str,
) -> Result<Receipt, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let current: Option<(bool, i32, Option<String>)> = sqlx::query_as(
        "select reconciled_at is not null, receipt_number, student_id
           from fee_payment where id = $1 and workspace_id = $2 for update",
    )
    .bind(id)
    .bind(&access.workspace_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((reconciled, number, student)) = current else {
        return Err(ApiError::not_found("That receipt was not found.").into());
    };
    if reconciled {
        sqlx::query(
            "update fee_payment set reconciled_at = null, reconciled_by_id = null, reconciled_by_name = '',
                    reconcile_reference = '', updated_at = now() at time zone 'utc' where id = $1",
        )
        .bind(id)
        .execute(&mut *conn)
        .await?;
        if let Some(student) = student {
            activity::log(
                conn,
                access,
                &Entry {
                    target_type: "student",
                    target_id: &student,
                    kind: "fee.reconciliation.removed",
                    summary: format!(
                        "took receipt {} back out of the reconciled pile",
                        esc(&receipt_label(i64::from(number)))
                    ),
                    details: json!({"paymentId": id}),
                },
            )
            .await?;
        }
    }
    let receipt = receipt::load(conn, &access.workspace_id, id)
        .await?
        .ok_or(ApiError::Internal)?;
    tx.commit().await?;
    Ok(receipt)
}

/// A count and what it adds up to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema, sqlx::FromRow)]
pub struct Tally {
    /// How many.
    pub count: i64,
    /// Minor units.
    pub amount: i64,
}

/// The week's unreconciled money, the whole backlog beside it, and the refunds waiting on a second
/// person.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReconciliationSummary {
    /// The institution's currency.
    pub currency: String,
    /// Today in the institution's time zone, `YYYY-MM-DD`.
    pub today: String,
    /// Monday of the week the second figure covers.
    pub week_from: String,
    /// Sunday of that week.
    pub week_to: String,
    /// Receipts whose money has not been matched yet.
    pub unreconciled: Tally,
    /// How much of this week's money is still waiting to be matched.
    pub week: Tally,
    /// Refunds someone asked for and nobody has decided.
    pub pending_refunds: Tally,
}

async fn summary(state: &AppState, workspace_id: &str) -> Result<ReconciliationSummary, AppError> {
    let mut tx = TenantTx::begin(&state.pool, workspace_id).await?;
    let conn = tx.conn();
    let (currency, today) = steps::settings(conn, workspace_id).await?;
    let week = week_bounds(&today).ok_or(ApiError::Internal)?;
    let untouched = "select count(*)::bigint as count, coalesce(sum(amount), 0)::bigint as amount from fee_payment
                      where workspace_id = $1 and voided_at is null and reconciled_at is null";
    let unreconciled: Tally = sqlx::query_as(untouched)
        .bind(workspace_id)
        .fetch_one(&mut *conn)
        .await?;
    let in_week: Tally = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{untouched} and paid_on >= $2::date and paid_on <= $3::date"
    )))
    .bind(workspace_id)
    .bind(&week.from)
    .bind(&week.to)
    .fetch_one(&mut *conn)
    .await?;
    let waiting: Tally = sqlx::query_as(
        "select count(*)::bigint as count, coalesce(sum(amount), 0)::bigint as amount from fee_refund
          where workspace_id = $1 and status = 'pending'",
    )
    .bind(workspace_id)
    .fetch_one(&mut *conn)
    .await?;
    tx.commit().await?;
    Ok(ReconciliationSummary {
        currency,
        today,
        week_from: week.from,
        week_to: week.to,
        unreconciled,
        week: in_week,
        pending_refunds: waiting,
    })
}

/// Match a receipt against the bank, a deposit or the till count.
#[utoipa::path(
    post,
    path = "/v1/fees/payments/{id}/reconcile",
    tag = "fees",
    params(("id" = String, Path, description = "The payment id")),
    request_body(content = Value, description = "reference?: the bank line, deposit or till count"),
    responses(
        (status = 200, body = ReceiptEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Voided or already matched", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::fees) async fn reconcile_handler(
    State(state): State<AppState>,
    access: Permitted<FeesEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<ReceiptEnvelope>, AppError> {
    record_id(&id)?;
    Ok(Json(ReceiptEnvelope {
        receipt: reconcile(&state, &access, &id, &body).await?,
    }))
}

/// Take a receipt back out of the reconciled pile.
#[utoipa::path(
    delete,
    path = "/v1/fees/payments/{id}/reconcile",
    tag = "fees",
    params(("id" = String, Path, description = "The payment id")),
    responses(
        (status = 200, description = "Out of the pile (also when it already was)", body = ReceiptEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::fees) async fn unreconcile_handler(
    State(state): State<AppState>,
    access: Permitted<FeesEdit>,
    Path(id): Path<String>,
) -> Result<Json<ReceiptEnvelope>, AppError> {
    record_id(&id)?;
    Ok(Json(ReceiptEnvelope {
        receipt: unreconcile(&state, &access, &id).await?,
    }))
}

/// This week's unmatched money, the backlog and refunds waiting.
#[utoipa::path(
    get,
    path = "/v1/fees/reconciliation",
    tag = "fees",
    responses(
        (status = 200, body = ReconciliationSummary),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::fees) async fn summary_handler(
    State(state): State<AppState>,
    access: Permitted<FeesView>,
) -> Result<Json<ReconciliationSummary>, AppError> {
    Ok(Json(summary(&state, &access.workspace_id).await?))
}
