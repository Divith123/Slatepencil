//! Sending part of a receipt back. A refund waits for a second person: whoever asked cannot decide
//! it, an approval checks once more that the receipt can still give the money back, and refunds
//! waiting at the same moment cannot together claim more than the receipt took.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_core::{
    money::{format_money, receipt_label},
    text::clean_text,
};
use domain_finance::fees::{may_decide_refund, refundable_amount};
use persistence::tenant::TenantTx;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::fees::{
    FeesDelete, FeesEdit, ReceiptEnvelope,
    payments::receipt::{self, Receipt},
    payments::steps,
    request::input::MAX_AMOUNT,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, record_id},
    shared::activity::{self, Entry, esc},
    state::AppState,
};

const REASON_MAX: usize = 200;
const ASK: &str = "Say why the money is going back.";

struct Ask {
    amount: i64,
    reason: String,
}

fn parse_ask(body: &Value) -> Result<Ask, ApiError> {
    let amount = body
        .get("amount")
        .and_then(Value::as_i64)
        .filter(|a| (1..=MAX_AMOUNT).contains(a))
        .ok_or_else(|| ApiError::invalid("Enter the amount to send back."))?;
    let reason = match body.get("reason") {
        Some(Value::String(s)) if !s.trim().is_empty() => {
            if s.trim().encode_utf16().count() > REASON_MAX {
                return Err(ApiError::invalid("Keep the reason under 200 characters."));
            }
            clean_text(s, REASON_MAX)
        }
        _ => return Err(ApiError::invalid(ASK)),
    };
    if reason.chars().count() < 3 {
        return Err(ApiError::invalid(ASK));
    }
    Ok(Ask { amount, reason })
}

struct Locked {
    amount: i64,
    voided: bool,
    student_id: Option<String>,
    number: i32,
}

/// Holds the receipt so two requests at once cannot both claim its last money. `decide` takes the
/// same lock, and so does voiding.
async fn lock_payment(
    conn: &mut PgConnection,
    workspace_id: &str,
    payment_id: &str,
) -> Result<Option<Locked>, sqlx::Error> {
    let row: Option<(i64, bool, Option<String>, i32)> = sqlx::query_as(
        "select amount, voided_at is not null, student_id, receipt_number
           from fee_payment where id = $1 and workspace_id = $2 for update",
    )
    .bind(payment_id)
    .bind(workspace_id)
    .fetch_optional(conn)
    .await?;
    Ok(row.map(|(amount, voided, student_id, number)| Locked {
        amount,
        voided,
        student_id,
        number,
    }))
}

async fn claimed(
    conn: &mut PgConnection,
    payment_id: &str,
    statuses: &[&str],
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("select coalesce(sum(amount), 0)::bigint from fee_refund where payment_id = $1 and status = any($2)")
        .bind(payment_id)
        .bind(statuses)
        .fetch_one(conn)
        .await
}

/// Asks for money to go back on a receipt. The request waits; it moves no money until someone other
/// than the person asking approves it.
pub(in crate::fees) async fn raise(
    state: &AppState,
    access: &Access,
    payment_id: &str,
    body: &Value,
) -> Result<Receipt, AppError> {
    let ask = parse_ask(body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let (currency, _) = steps::settings(conn, &access.workspace_id).await?;

    let payment = lock_payment(conn, &access.workspace_id, payment_id)
        .await?
        .ok_or_else(|| ApiError::not_found("That receipt was not found."))?;
    if payment.voided {
        return Err(ApiError::conflict("voided", "A voided receipt has nothing to refund.").into());
    }
    let waiting = claimed(conn, payment_id, &["approved", "pending"]).await?;
    if ask.amount > refundable_amount(payment.amount, waiting) {
        return Err(ApiError::invalid(
            "That is more than the receipt can still give back, counting refunds still waiting.",
        )
        .into());
    }

    let refund_id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into fee_refund (id, workspace_id, payment_id, amount, reason, raised_by_id, raised_by_name)
         values ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(&refund_id)
    .bind(&access.workspace_id)
    .bind(payment_id)
    .bind(ask.amount)
    .bind(&ask.reason)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await?;

    if let Some(student) = &payment.student_id {
        activity::log(
            conn,
            access,
            &Entry {
                target_type: "student",
                target_id: student,
                kind: "fee.refund.requested",
                summary: format!(
                    "asked for {} back on receipt {}: {}",
                    esc(&format_money(ask.amount, &currency)),
                    esc(&receipt_label(i64::from(payment.number))),
                    esc(&ask.reason)
                ),
                details: json!({"paymentId": payment_id, "refundId": refund_id, "amount": ask.amount}),
            },
        )
        .await?;
    }
    let receipt = receipt::load(conn, &access.workspace_id, payment_id)
        .await?
        .ok_or(ApiError::Internal)?;
    tx.commit().await?;
    Ok(receipt)
}

struct Decision {
    approve: bool,
    note: String,
}

fn parse_decision(body: &Value) -> Result<Decision, ApiError> {
    let approve = match body.get("decision").and_then(Value::as_str) {
        Some("approve") => true,
        Some("reject") => false,
        _ => return Err(ApiError::invalid("Approve or decline the refund.")),
    };
    let note = match body.get("note") {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) if s.trim().encode_utf16().count() > REASON_MAX => {
            return Err(ApiError::invalid("Keep the note under 200 characters."));
        }
        Some(Value::String(s)) => clean_text(s, REASON_MAX),
        Some(_) => return Err(ApiError::invalid("note must be a string")),
    };
    Ok(Decision { approve, note })
}

struct Decided<'a> {
    approve: bool,
    note: &'a str,
    amount: i64,
    number: i32,
}

/// The timeline entry for a decision, in the deciding transaction.
async fn log_decision(
    conn: &mut PgConnection,
    access: &Access,
    student: &str,
    (payment_id, refund_id): (&str, &str),
    decided: &Decided<'_>,
) -> Result<(), sqlx::Error> {
    let (currency, _) = steps::settings(conn, &access.workspace_id).await?;
    let money = esc(&format_money(decided.amount, &currency));
    let label = esc(&receipt_label(i64::from(decided.number)));
    let note = if decided.note.is_empty() {
        String::new()
    } else {
        format!(": {}", esc(decided.note))
    };
    let (kind, summary) = if decided.approve {
        (
            "fee.refund.approved",
            format!("approved {money} back on receipt {label}{note}"),
        )
    } else {
        (
            "fee.refund.rejected",
            format!("declined the {money} refund on receipt {label}{note}"),
        )
    };
    activity::log(
        conn,
        access,
        &Entry { target_type: "student", target_id: student, kind, summary, details: json!({"paymentId": payment_id, "refundId": refund_id, "amount": decided.amount}) },
    )
    .await
}

/// Approves or declines a refund that is waiting. The person who raised it cannot be the one who
/// decides it.
pub(in crate::fees) async fn decide(
    state: &AppState,
    access: &Access,
    refund_id: &str,
    body: &Value,
) -> Result<Receipt, AppError> {
    let decision = parse_decision(body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();

    let found: Option<(String, String, i64, Option<String>)> =
        sqlx::query_as("select payment_id, status, amount, raised_by_id from fee_refund where id = $1 and workspace_id = $2")
            .bind(refund_id)
            .bind(&access.workspace_id)
            .fetch_optional(&mut *conn)
            .await?;
    let Some((payment_id, status, amount, raised_by)) = found else {
        return Err(ApiError::not_found("That refund was not found.").into());
    };
    if status != "pending" {
        return Err(ApiError::conflict("decided", "This refund has already been decided.").into());
    }
    if !may_decide_refund(raised_by.as_deref(), &access.member_id) {
        return Err(ApiError::conflict(
            "same-person",
            "Someone other than the person who raised it has to decide.",
        )
        .into());
    }

    let payment = lock_payment(conn, &access.workspace_id, &payment_id)
        .await?
        .ok_or_else(|| ApiError::not_found("That receipt was not found."))?;
    if payment.voided {
        return Err(ApiError::conflict("voided", "A voided receipt has nothing to refund.").into());
    }
    if decision.approve
        && amount
            > refundable_amount(
                payment.amount,
                claimed(conn, &payment_id, &["approved"]).await?,
            )
    {
        return Err(ApiError::invalid("That is more than the receipt can still give back.").into());
    }

    let new_status = if decision.approve {
        "approved"
    } else {
        "rejected"
    };
    let done = sqlx::query(
        "update fee_refund set status = $2, decided_by_id = $3, decided_by_name = $4,
                decided_at = now() at time zone 'utc', decision_note = $5, updated_at = now() at time zone 'utc'
          where id = $1 and status = 'pending'",
    )
    .bind(refund_id)
    .bind(new_status)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .bind(&decision.note)
    .execute(&mut *conn)
    .await?;
    if done.rows_affected() != 1 {
        return Err(ApiError::conflict("decided", "This refund has already been decided.").into());
    }

    if let Some(student) = &payment.student_id {
        let decided = Decided {
            approve: decision.approve,
            note: &decision.note,
            amount,
            number: payment.number,
        };
        log_decision(conn, access, student, (&payment_id, refund_id), &decided).await?;
    }
    let receipt = receipt::load(conn, &access.workspace_id, &payment_id)
        .await?
        .ok_or(ApiError::Internal)?;
    if decision.approve {
        crate::ledger::refund_approved(conn, access, refund_id).await?;
    }
    tx.commit().await?;
    Ok(receipt)
}

/// Ask for part of a receipt to be sent back; someone else approves it.
#[utoipa::path(
    post,
    path = "/v1/fees/payments/{id}/refunds",
    tag = "fees",
    params(("id" = String, Path, description = "The payment id")),
    request_body(content = Value, description = "amount (minor units), reason (at least three characters)"),
    responses(
        (status = 200, description = "Raised; the receipt now lists it as pending", body = ReceiptEnvelope),
        (status = 400, description = "More than the receipt can still give back, or a field is wrong", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The receipt is voided", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::fees) async fn raise_handler(
    State(state): State<AppState>,
    access: Permitted<FeesEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<ReceiptEnvelope>, AppError> {
    record_id(&id)?;
    Ok(Json(ReceiptEnvelope {
        receipt: raise(&state, &access, &id, &body).await?,
    }))
}

/// Approve or decline a refund; not the person who raised it.
#[utoipa::path(
    post,
    path = "/v1/fees/refunds/{id}/decision",
    tag = "fees",
    params(("id" = String, Path, description = "The refund id")),
    request_body(content = Value, description = "decision: approve or reject; note?"),
    responses(
        (status = 200, description = "Decided; the receipt shows the outcome", body = ReceiptEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Already decided, same person, or the receipt is voided", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::fees) async fn decide_handler(
    State(state): State<AppState>,
    access: Permitted<FeesDelete>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<ReceiptEnvelope>, AppError> {
    record_id(&id)?;
    Ok(Json(ReceiptEnvelope {
        receipt: decide(&state, &access, &id, &body).await?,
    }))
}
