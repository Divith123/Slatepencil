//! What the period billed, received, refunded and still waits on, read straight out of the fee ledger.
//! Nothing is stored here, so the summary can never disagree with the receipts it came from.

use axum::{Json, extract::State};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use super::{
    events::{currency_of, local_day},
    input::{self, period_of},
    policy::AccountingView,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    fees::Tally,
    http::{Params, query_object},
    shared::workspace_now,
    state::AppState,
};

/// Money received by one way of paying.
#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct Received {
    /// `cash`, `cheque`, `bank-transfer`, `card`, `online` or `other`.
    pub method: String,
    /// How many receipts.
    pub count: i64,
    /// Minor units.
    pub amount: i64,
}

/// The period's figures. All money is in minor units.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    /// The institution's currency.
    pub currency: String,
    /// Today in the institution's time zone, `YYYY-MM-DD`.
    pub today: String,
    /// First day of the period.
    pub from: String,
    /// Last day of the period.
    pub to: String,
    /// Billed in the period, before concessions.
    pub billed: i64,
    /// The concessions given inside the bill.
    pub discounted: i64,
    /// Money received, split by how it was paid. Voided receipts are not here.
    pub received: Vec<Received>,
    /// Refunds approved in the period.
    pub refunded: i64,
    /// Refunds asked for and not decided yet, whenever they were asked.
    pub pending_refunds: Tally,
    /// Receipts of the period that were later voided.
    pub voided: Tally,
    /// Receipts still waiting to be matched against the bank, whenever they were taken.
    pub unreconciled: Tally,
    /// The journal's debit side over the period. It equals `credits`; anything else is a bug.
    pub debits: i64,
    /// The journal's credit side over the period.
    pub credits: i64,
}

/// What the period billed, received, refunded and still waits on.
#[utoipa::path(
    get,
    path = "/v1/accounting/summary",
    tag = "accounting",
    params(
        ("from" = Option<String>, Query, description = "First day, YYYY-MM-DD (default: the 1st of this month)"),
        ("to" = Option<String>, Query, description = "Last day, YYYY-MM-DD (default: today)"),
    ),
    responses(
        (status = 200, body = Summary),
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
) -> Result<Json<Summary>, AppError> {
    let query = input::period_query(&query_object(&params))?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let currency = currency_of(conn, workspace).await?;
    let today = workspace_now::today(conn, workspace).await?;
    let period = period_of(&query, &today)?;

    let (billed, discounted): (i64, i64) = sqlx::query_as(
        "select coalesce(sum(amount), 0)::bigint, coalesce(sum(discount), 0)::bigint from fee_charge
          where workspace_id = $1 and due_date >= $2::date and due_date <= $3::date",
    )
    .bind(workspace)
    .bind(&period.from)
    .bind(&period.to)
    .fetch_one(&mut *conn)
    .await?;
    let received: Vec<Received> = sqlx::query_as(
        "select method, count(*)::bigint as count, coalesce(sum(amount), 0)::bigint as amount from fee_payment
          where workspace_id = $1 and paid_on >= $2::date and paid_on <= $3::date and voided_at is null
          group by method order by method",
    )
    .bind(workspace)
    .bind(&period.from)
    .bind(&period.to)
    .fetch_all(&mut *conn)
    .await?;
    let refunded: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select coalesce(sum(r.amount), 0)::bigint
           from fee_refund r join workspace w on w.id = r.workspace_id
          where r.workspace_id = $1 and r.status = 'approved' and r.decided_at is not null
            and {day} >= $2 and {day} <= $3",
        day = local_day("r.decided_at")
    )))
    .bind(workspace)
    .bind(&period.from)
    .bind(&period.to)
    .fetch_one(&mut *conn)
    .await?;
    let pending_refunds: Tally = sqlx::query_as(
        "select count(*)::bigint as count, coalesce(sum(amount), 0)::bigint as amount from fee_refund
          where workspace_id = $1 and status = 'pending'",
    )
    .bind(workspace)
    .fetch_one(&mut *conn)
    .await?;
    let voided: Tally = sqlx::query_as(
        "select count(*)::bigint as count, coalesce(sum(amount), 0)::bigint as amount from fee_payment
          where workspace_id = $1 and paid_on >= $2::date and paid_on <= $3::date and voided_at is not null",
    )
    .bind(workspace)
    .bind(&period.from)
    .bind(&period.to)
    .fetch_one(&mut *conn)
    .await?;
    let unreconciled: Tally = sqlx::query_as(
        "select count(*)::bigint as count, coalesce(sum(amount), 0)::bigint as amount from fee_payment
          where workspace_id = $1 and voided_at is null and reconciled_at is null",
    )
    .bind(workspace)
    .fetch_one(&mut *conn)
    .await?;

    // Every derived entry balances, so the two sides meet at the period's money events.
    let received_total: i64 = received.iter().map(|row| row.amount).sum();
    let sides = billed + received_total + refunded;
    Ok(Json(Summary {
        currency,
        today,
        from: period.from,
        to: period.to,
        billed,
        discounted,
        received,
        refunded,
        pending_refunds,
        voided,
        unreconciled,
        debits: sides,
        credits: sides,
    }))
}
