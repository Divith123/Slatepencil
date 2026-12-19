//! Fees: the fee structure, charges, a student's ledger and the dues, taking payments, receipts,
//! voids, refunds, reconciliation and the fee desk's figures.

mod billing;
mod payments;
pub mod request;
mod structure;

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

pub use billing::charge_edit::ChargeEnvelope;
pub use billing::charges::Created;
pub use billing::dues::{DueList, DueRow};
pub(crate) use billing::ledger::CHARGE_COLUMNS;
pub use billing::ledger::{Ledger, LedgerCharge, LedgerStudent};
pub use billing::summary::FeeSummary;
pub use payments::list::{PaymentList, PaymentRow};
pub(crate) use payments::receipt::load as load_receipt;
pub use payments::receipt::{Letterhead, Line, Receipt, Refund};
pub use payments::reconcile::{ReconciliationSummary, Tally};
pub use request::input::{METHODS, PaymentInput};
pub use request::kit::Kept;
pub use structure::item_run::ChargeRun;
pub use structure::item_write::FeeItems;
pub use structure::items::{FeeItem, FeeItemEnvelope, FeeItemList};

use crate::{
    error::AppError,
    extract::access::{Permitted, Policy},
    http::{JsonBody, record_id},
    state::AppState,
};

/// `fees.edit`: taking money, asking for refunds, matching receipts.
pub struct FeesEdit;
impl Policy for FeesEdit {
    const ANY_OF: &'static [&'static str] = &["fees.edit"];
}

/// `fees.view`: reading receipts and figures.
pub struct FeesView;
impl Policy for FeesView {
    const ANY_OF: &'static [&'static str] = &["fees.view"];
}

/// `fees.delete`: voiding a payment and deciding a refund.
pub struct FeesDelete;
impl Policy for FeesDelete {
    const ANY_OF: &'static [&'static str] = &["fees.delete"];
}

/// A receipt wrapped as the legacy API wrapped it.
#[derive(Debug, Serialize, ToSchema)]
pub struct ReceiptEnvelope {
    /// The receipt.
    pub receipt: Receipt,
}

/// Record money received from a student and issue a receipt.
///
/// Send an `Idempotency-Key` header (or `clientRequestId` in the body) so a retry after a timeout
/// returns the receipt it already created instead of taking the money twice. Reusing a key with a
/// different payment is a 409.
#[utoipa::path(
    post,
    path = "/v1/fees/payments",
    tag = "fees",
    request_body(content = Value, description = "studentId, amount (minor units), method, paidOn?, reference?, note?, chargeIds?, clientRequestId?"),
    params(("Idempotency-Key" = Option<String>, Header, description = "8 to 64 of A-Z a-z 0-9 . _ : -")),
    responses(
        (status = 201, description = "Recorded", body = ReceiptEnvelope),
        (status = 200, description = "A retry of an attempt that had already landed", body = ReceiptEnvelope),
        (status = 400, description = "A rule the caller can fix", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, description = "Not signed in", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "The role cannot take payments", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such student here", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The key was used for a different payment", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
async fn record_payment(
    State(state): State<AppState>,
    access: Permitted<FeesEdit>,
    headers: HeaderMap,
    JsonBody(body): JsonBody,
) -> Result<Response, AppError> {
    let key = headers.get("idempotency-key").and_then(|v| v.to_str().ok());
    let input = PaymentInput::parse(&body, key)?;
    let done = payments::record::record(&state.pool, &access, &input).await?;
    let status = if done.replay {
        StatusCode::OK
    } else {
        StatusCode::CREATED
    };
    let mut response = (
        status,
        Json(ReceiptEnvelope {
            receipt: done.receipt,
        }),
    )
        .into_response();
    if done.replay {
        response
            .headers_mut()
            .insert("idempotent-replay", HeaderValue::from_static("true"));
    }
    Ok(response)
}

/// One receipt, with its lines, refunds and letterhead.
#[utoipa::path(
    get,
    path = "/v1/fees/payments/{id}",
    tag = "fees",
    params(("id" = String, Path, description = "The payment id")),
    responses(
        (status = 200, body = ReceiptEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such receipt in this institution", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
async fn read_payment(
    State(state): State<AppState>,
    access: Permitted<FeesView>,
    Path(id): Path<String>,
) -> Result<Json<ReceiptEnvelope>, AppError> {
    // An id that cannot belong to any record is a record that does not exist, as it always was.
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let receipt = payments::receipt::load(tx.conn(), &access.workspace_id, &id)
        .await?
        .ok_or_else(|| ApiError::not_found("That receipt was not found."))?;
    Ok(Json(ReceiptEnvelope { receipt }))
}

/// The fee routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(record_payment, payments::list::handler))
        .routes(routes!(read_payment))
        .routes(routes!(payments::void::handler))
        .routes(routes!(payments::refunds::raise_handler))
        .routes(routes!(payments::refunds::decide_handler))
        .routes(routes!(
            payments::reconcile::reconcile_handler,
            payments::reconcile::unreconcile_handler
        ))
        .routes(routes!(payments::reconcile::summary_handler))
        .routes(routes!(billing::summary::handler))
        .routes(routes!(billing::dues::handler))
        .routes(routes!(billing::ledger::handler))
        .routes(routes!(billing::charges::create))
        .routes(routes!(
            billing::charge_edit::update,
            billing::charge_edit::remove
        ))
        .routes(routes!(
            structure::items::list,
            structure::item_write::create
        ))
        .routes(routes!(
            structure::item_write::update,
            structure::item_write::remove
        ))
        .routes(routes!(structure::item_run::handler))
}
