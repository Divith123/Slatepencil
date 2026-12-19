//! The period's refunds, voided receipts and concessions, newest first.

use axum::{Json, extract::State};
use domain_core::money::receipt_label;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use super::{
    events::{currency_of, local_day},
    input::{self, Period, period_of},
    policy::AccountingView,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Params, query_object},
    shared::workspace_now,
    state::AppState,
};

/// One line of the adjustment log: a refund, a voided receipt or a concession.
#[derive(Debug, Serialize, ToSchema)]
pub struct Adjustment {
    /// Names the row: the refund's id, or the payment or charge the event happened to.
    pub id: String,
    /// The day it happened, in the institution's time zone: `YYYY-MM-DD`.
    pub date: String,
    /// `refund`, `void` or `discount`.
    pub kind: &'static str,
    /// What happened, such as `Refund of R-0007`.
    pub label: String,
    /// Minor units.
    pub amount: i64,
    /// Who did it, when the record keeps a name.
    pub by: String,
    /// Why, in the words of whoever did it.
    pub note: String,
    /// For a refund: `pending`, `approved` or `rejected`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// The period's adjustments.
#[derive(Debug, Serialize, ToSchema)]
pub struct Adjustments {
    /// The institution's currency.
    pub currency: String,
    /// Today in the institution's time zone, `YYYY-MM-DD`.
    pub today: String,
    /// Newest first.
    pub adjustments: Vec<Adjustment>,
}

#[derive(FromRow)]
struct RefundRow {
    id: String,
    amount: i64,
    reason: String,
    status: String,
    raised_by_name: String,
    date: String,
    decided_by_name: String,
    decision_note: String,
    receipt_number: i32,
}

#[derive(FromRow)]
struct VoidRow {
    id: String,
    receipt_number: i32,
    amount: i64,
    date: String,
    voided_by_name: String,
    void_reason: String,
}

#[derive(FromRow)]
struct DiscountRow {
    id: String,
    name: String,
    discount: i64,
    discount_note: String,
    due_date: String,
}

async fn refund_rows(
    conn: &mut PgConnection,
    workspace: &str,
    period: &Period,
) -> Result<Vec<Adjustment>, sqlx::Error> {
    let refunds: Vec<RefundRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select r.id, r.amount, r.reason, r.status, r.raised_by_name,
                {} as date, r.decided_by_name, r.decision_note, p.receipt_number
           from fee_refund r
           join fee_payment p on p.id = r.payment_id
           join workspace w on w.id = r.workspace_id
          where r.workspace_id = $1
          order by r.raised_at, r.id",
        local_day("coalesce(r.decided_at, r.raised_at)")
    )))
    .bind(workspace)
    .fetch_all(conn)
    .await?;
    Ok(refunds
        .into_iter()
        .filter(|row| row.date >= period.from && row.date <= period.to)
        .map(|row| {
            let by = if row.decided_by_name.is_empty() {
                row.raised_by_name
            } else {
                row.decided_by_name
            };
            let note = [row.reason, row.decision_note]
                .into_iter()
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(" \u{2014} ");
            Adjustment {
                id: row.id,
                date: row.date,
                kind: "refund",
                label: format!("Refund of {}", receipt_label(i64::from(row.receipt_number))),
                amount: row.amount,
                by,
                note,
                status: Some(row.status),
            }
        })
        .collect())
}

async fn void_rows(
    conn: &mut PgConnection,
    workspace: &str,
    period: &Period,
) -> Result<Vec<Adjustment>, sqlx::Error> {
    let voids: Vec<VoidRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select p.id, p.receipt_number, p.amount, {} as date, p.voided_by_name, p.void_reason
           from fee_payment p join workspace w on w.id = p.workspace_id
          where p.workspace_id = $1 and p.voided_at is not null and p.paid_on >= $2::date and p.paid_on <= $3::date
          order by p.paid_on desc, p.receipt_number desc",
        local_day("p.voided_at")
    )))
    .bind(workspace)
    .bind(&period.from)
    .bind(&period.to)
    .fetch_all(conn)
    .await?;
    Ok(voids
        .into_iter()
        .map(|row| Adjustment {
            id: format!("void-{}", row.id),
            date: row.date,
            kind: "void",
            label: format!(
                "Receipt {} voided",
                receipt_label(i64::from(row.receipt_number))
            ),
            amount: row.amount,
            by: row.voided_by_name,
            note: row.void_reason,
            status: None,
        })
        .collect())
}

async fn discount_rows(
    conn: &mut PgConnection,
    workspace: &str,
    period: &Period,
) -> Result<Vec<Adjustment>, sqlx::Error> {
    let discounts: Vec<DiscountRow> = sqlx::query_as(
        "select id, name, discount, discount_note, due_date::text as due_date from fee_charge
          where workspace_id = $1 and discount >= 1 and due_date >= $2::date and due_date <= $3::date
          order by due_date desc, id",
    )
    .bind(workspace)
    .bind(&period.from)
    .bind(&period.to)
    .fetch_all(conn)
    .await?;
    Ok(discounts
        .into_iter()
        .map(|row| Adjustment {
            id: format!("discount-{}", row.id),
            date: row.due_date,
            kind: "discount",
            label: format!("Charge {}", row.name),
            amount: row.discount,
            by: String::new(),
            note: row.discount_note,
            status: None,
        })
        .collect())
}

/// The period's refunds, voided receipts and concessions, newest first.
#[utoipa::path(
    get,
    path = "/v1/accounting/adjustments",
    tag = "accounting",
    params(
        ("from" = Option<String>, Query, description = "First day, YYYY-MM-DD (default: the 1st of this month)"),
        ("to" = Option<String>, Query, description = "Last day, YYYY-MM-DD (default: today)"),
    ),
    responses(
        (status = 200, body = Adjustments),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn handler(
    State(state): State<AppState>,
    access: Permitted<AccountingView>,
    params: Params,
) -> Result<Json<Adjustments>, AppError> {
    let query = input::period_query(&query_object(&params))?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let currency = currency_of(conn, workspace).await?;
    let today = workspace_now::today(conn, workspace).await?;
    let period = period_of(&query, &today)?;
    let mut rows = refund_rows(conn, workspace, &period).await?;
    rows.extend(void_rows(conn, workspace, &period).await?);
    rows.extend(discount_rows(conn, workspace, &period).await?);
    rows.sort_by(|a, b| b.date.cmp(&a.date));
    Ok(Json(Adjustments {
        currency,
        today,
        adjustments: rows,
    }))
}
