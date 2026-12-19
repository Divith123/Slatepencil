//! A child's fees and receipts as the family sees them.

use axum::{
    Json,
    extract::{Path, State},
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::portal::model::{PortalChild, own};
use crate::{
    error::AppError,
    extract::kinds::Parent,
    fees::{CHARGE_COLUMNS, LedgerCharge, Receipt, load_receipt},
    http::record_id,
    shared::workspace_now,
    state::AppState,
};
use api_contract::ApiError;

/// What a child owes.
pub(in crate::portal) struct Money {
    pub(in crate::portal) owed: i64,
    pub(in crate::portal) overdue: i64,
}

/// A child's charges with what has been paid on each, the soonest due first, judged on `today`.
async fn charges_of(
    conn: &mut PgConnection,
    workspace: &str,
    student: &str,
    today: &str,
) -> Result<Vec<LedgerCharge>, sqlx::Error> {
    let charges: Vec<LedgerCharge> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {CHARGE_COLUMNS} from fee_charge c
          where c.student_id = $1 and c.workspace_id = $2
          order by c.due_date, c.created_at, c.id"
    )))
    .bind(student)
    .bind(workspace)
    .fetch_all(conn)
    .await?;
    Ok(charges.into_iter().map(|c| c.judged(today)).collect())
}

fn money_from(charges: &[LedgerCharge]) -> Money {
    let open = || charges.iter().filter(|c| c.balance > 0);
    Money {
        owed: open().map(|c| c.balance).sum(),
        overdue: open()
            .filter(|c| c.status == "overdue")
            .map(|c| c.balance)
            .sum(),
    }
}

/// What a child owes and how much of it is past due.
pub(in crate::portal) async fn money_of(
    conn: &mut PgConnection,
    workspace: &str,
    student: &str,
    today: &str,
) -> Result<Money, sqlx::Error> {
    Ok(money_from(
        &charges_of(conn, workspace, student, today).await?,
    ))
}

/// One charge on a child.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PortalCharge {
    /// The charge.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// Before the discount (minor units).
    pub amount: i64,
    /// The concession on it.
    pub discount: i64,
    /// `YYYY-MM-DD`.
    pub due_date: String,
    /// Paid so far.
    pub paid: i64,
    /// Still owed.
    pub balance: i64,
    /// `paid`, `partial`, `unpaid` or `overdue`.
    pub status: String,
}

/// One receipt in a child's list.
#[derive(Debug, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct PortalPayment {
    /// The payment.
    pub id: String,
    /// The number printed on the receipt.
    pub receipt_number: i32,
    /// Minor units.
    pub amount: i64,
    /// How it was paid.
    pub method: String,
    /// `YYYY-MM-DD`.
    pub paid_on: String,
    /// A cheque number or transaction id.
    pub reference: String,
    /// Whether it was voided.
    pub voided: bool,
}

/// What a child owes and what has been paid.
#[derive(Debug, Serialize, ToSchema)]
pub struct PortalFees {
    /// The child.
    pub child: PortalChild,
    /// The school's currency.
    pub currency: String,
    /// Today at the school.
    pub today: String,
    /// Everything still owed (minor units).
    pub owed: i64,
    /// Of which past its due day.
    pub overdue: i64,
    /// The charges, the soonest due first.
    pub charges: Vec<PortalCharge>,
    /// The receipts, newest first.
    pub payments: Vec<PortalPayment>,
}

/// `{ "receipt": … }`.
#[derive(Debug, Serialize, ToSchema)]
pub struct PortalReceiptEnvelope {
    /// The receipt.
    pub receipt: Receipt,
}

/// What a child owes and what has been paid.
#[utoipa::path(
    get,
    path = "/v1/portal/children/{id}/fees",
    tag = "portal",
    params(("id" = String, Path, description = "The child")),
    responses(
        (status = 200, body = PortalFees),
        (status = 404, description = "Not one of the parent's children", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::portal) async fn fees(
    State(state): State<AppState>,
    parent: Parent,
    Path(id): Path<String>,
) -> Result<Json<PortalFees>, AppError> {
    record_id(&id)?;
    let child = own(&parent, &id)?;
    let workspace = parent.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, workspace).await?;
    let currency: String = sqlx::query_scalar("select currency from workspace where id = $1")
        .bind(workspace)
        .fetch_one(&mut *conn)
        .await?;
    let charges = charges_of(conn, workspace, &id, &today).await?;
    let payments: Vec<PortalPayment> = sqlx::query_as(
        "select id, receipt_number, amount, method, paid_on::text as paid_on, reference,
                voided_at is not null as voided
           from fee_payment where workspace_id = $1 and student_id = $2
          order by paid_on desc, receipt_number desc",
    )
    .bind(workspace)
    .bind(&id)
    .fetch_all(conn)
    .await?;
    let money = money_from(&charges);
    Ok(Json(PortalFees {
        child,
        currency,
        today,
        owed: money.owed,
        overdue: money.overdue,
        charges: charges
            .into_iter()
            .map(|c| PortalCharge {
                id: c.id,
                name: c.name,
                amount: c.amount,
                discount: c.discount,
                due_date: c.due_date,
                paid: c.paid,
                balance: c.balance,
                status: c.status,
            })
            .collect(),
        payments,
    }))
}

/// A receipt issued for one of the parent's children. Anyone else's receipt is not found.
#[utoipa::path(
    get,
    path = "/v1/portal/receipts/{id}",
    tag = "portal",
    params(("id" = String, Path, description = "The receipt")),
    responses(
        (status = 200, body = PortalReceiptEnvelope),
        (status = 404, description = "Not a receipt for one of the parent's children", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::portal) async fn receipt(
    State(state): State<AppState>,
    parent: Parent,
    Path(id): Path<String>,
) -> Result<Json<PortalReceiptEnvelope>, AppError> {
    record_id(&id)?;
    let gone = || ApiError::not_found("That receipt was not found.");
    let mut tx = TenantTx::begin(&state.pool, &parent.workspace_id).await?;
    let receipt = load_receipt(tx.conn(), &parent.workspace_id, &id)
        .await?
        .ok_or_else(gone)?;
    let own = receipt
        .student_id
        .as_deref()
        .is_some_and(|student| parent.children.iter().any(|c| c.id == student));
    if !own {
        return Err(gone().into());
    }
    Ok(Json(PortalReceiptEnvelope { receipt }))
}
