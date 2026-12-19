//! What has been billed, received and is still due.

use axum::{Json, extract::State};
use persistence::tenant::TenantTx;
use serde::Serialize;
use utoipa::ToSchema;

use crate::fees::{FeesView, payments::steps};
use crate::{error::AppError, extract::access::Permitted, state::AppState};

/// The fee desk's headline figures, all in minor units.
#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct FeeSummary {
    /// The institution's currency.
    #[sqlx(skip)]
    pub currency: String,
    /// Today in the institution's time zone, `YYYY-MM-DD`.
    #[sqlx(skip)]
    pub today: String,
    /// Billed so far, after discounts.
    pub charged: i64,
    /// Received so far, voided payments excluded.
    pub collected: i64,
    /// Billed and not yet received.
    #[sqlx(skip)]
    pub due: i64,
    /// The part of what is due that is past its date.
    pub overdue: i64,
    /// Students who still owe something.
    pub students_owing: i64,
    /// Received today, voided payments excluded.
    #[sqlx(skip)]
    pub collected_today: i64,
}

/// What has been billed, received and is still due.
#[utoipa::path(
    get,
    path = "/v1/fees/summary",
    tag = "fees",
    responses(
        (status = 200, body = FeeSummary),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::fees) async fn handler(
    State(state): State<AppState>,
    access: Permitted<FeesView>,
) -> Result<Json<FeeSummary>, AppError> {
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let (currency, today) = steps::settings(conn, workspace).await?;
    let mut totals: FeeSummary = sqlx::query_as(
        "with paid as (
            select l.charge_id, sum(l.amount) as total
              from fee_payment_line l join fee_payment p on p.id = l.payment_id
             where p.workspace_id = $1 and p.voided_at is null
             group by l.charge_id)
         select coalesce(sum(c.amount - c.discount), 0)::bigint as charged,
                coalesce(sum(coalesce(paid.total, 0)), 0)::bigint as collected,
                coalesce(sum(case when c.due_date < $2::date then c.amount - c.discount - coalesce(paid.total, 0) else 0 end), 0)::bigint as overdue,
                count(distinct case when c.amount - c.discount - coalesce(paid.total, 0) > 0 then c.student_id end)::bigint as students_owing
           from fee_charge c left join paid on paid.charge_id = c.id
          where c.workspace_id = $1",
    )
    .bind(workspace)
    .bind(&today)
    .fetch_one(&mut *conn)
    .await?;
    totals.collected_today = sqlx::query_scalar(
        "select coalesce(sum(amount), 0)::bigint from fee_payment where workspace_id = $1 and paid_on = $2::date and voided_at is null",
    )
    .bind(workspace)
    .bind(&today)
    .fetch_one(&mut *conn)
    .await?;
    tx.commit().await?;
    totals.currency = currency;
    totals.today = today;
    totals.due = totals.charged - totals.collected;
    Ok(Json(totals))
}
