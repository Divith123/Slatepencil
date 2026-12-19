//! The money events a journal is derived from, read out of the fee ledger and the posted pay runs.
//! Nothing is stored: the entries are made from these whenever they are asked for.

use domain_finance::accounting::{ChargeEvent, Events, PayRunEvent, PaymentEvent, RefundEvent};
use sqlx::PgConnection;

use super::input::Period;

/// The institution's time zone, or UTC when the stored name is not one PostgreSQL knows (the legacy
/// fell back the same way). For selects over `workspace w`.
pub(super) const LOCAL_ZONE: &str = "case when exists (select 1 from pg_timezone_names z where z.name = w.timezone) then w.timezone else 'UTC' end";

/// The day a stored timestamp (UTC wall clock) falls on in the institution's own time zone.
pub(crate) fn local_day(column: &str) -> String {
    format!("to_char(({column} at time zone 'UTC') at time zone ({LOCAL_ZONE}), 'YYYY-MM-DD')")
}

/// The institution's currency.
pub(super) async fn currency_of(
    conn: &mut PgConnection,
    workspace_id: &str,
) -> Result<String, sqlx::Error> {
    sqlx::query_scalar("select currency from workspace where id = $1")
        .bind(workspace_id)
        .fetch_one(conn)
        .await
}

/// The bills of the period, as the journal's charge entries need them.
async fn charges(
    conn: &mut PgConnection,
    workspace_id: &str,
    period: &Period,
) -> Result<Vec<ChargeEvent>, sqlx::Error> {
    let rows: Vec<(String, String, i64, i64, String)> = sqlx::query_as(
        "select id, name, amount, discount, due_date::text from fee_charge
          where workspace_id = $1 and due_date >= $2::date and due_date <= $3::date",
    )
    .bind(workspace_id)
    .bind(&period.from)
    .bind(&period.to)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, name, amount, discount, due_date)| ChargeEvent {
            id,
            name,
            amount,
            discount,
            due_date,
        })
        .collect())
}

/// The receipts of the period that count. Voided ones never do.
async fn payments(
    conn: &mut PgConnection,
    workspace_id: &str,
    period: &Period,
) -> Result<Vec<PaymentEvent>, sqlx::Error> {
    let rows: Vec<(String, i32, i64, String, String)> = sqlx::query_as(
        "select id, receipt_number, amount, method, paid_on::text from fee_payment
          where workspace_id = $1 and voided_at is null and paid_on >= $2::date and paid_on <= $3::date",
    )
    .bind(workspace_id)
    .bind(&period.from)
    .bind(&period.to)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, receipt, amount, method, paid_on)| PaymentEvent {
            id,
            receipt_number: i64::from(receipt),
            amount,
            method,
            paid_on,
        })
        .collect())
}

/// The refunds approved in the period, with the day the money went out. The decision moment is a
/// timestamp, so the day depends on the institution's time zone and is worked out by the database.
async fn refunds(
    conn: &mut PgConnection,
    workspace_id: &str,
) -> Result<Vec<RefundEvent>, sqlx::Error> {
    let rows: Vec<(String, i64, String, String, i32)> =
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "select r.id, r.amount, {} as decided_on, p.method, p.receipt_number
           from fee_refund r
           join fee_payment p on p.id = r.payment_id
           join workspace w on w.id = r.workspace_id
          where r.workspace_id = $1 and r.status = 'approved' and r.decided_at is not null",
            local_day("r.decided_at")
        )))
        .bind(workspace_id)
        .fetch_all(conn)
        .await?;
    Ok(rows
        .into_iter()
        .map(|(id, amount, decided_on, method, receipt)| RefundEvent {
            id,
            amount,
            decided_on,
            method,
            receipt_number: i64::from(receipt),
        })
        .collect())
}

/// The posted pay runs, with what they paid. A run that was never posted posts nothing, and the
/// totals come off the payslips the run froze when it was prepared.
async fn pay_runs(
    conn: &mut PgConnection,
    workspace_id: &str,
) -> Result<Vec<PayRunEvent>, sqlx::Error> {
    let rows: Vec<(String, i32, i32, String, i64, i64, i64)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select r.id, r.year, r.month, {} as posted_on,
                coalesce(sum(s.gross), 0)::bigint, coalesce(sum(s.deductions), 0)::bigint, coalesce(sum(s.net), 0)::bigint
           from pay_run r
           join payslip s on s.run_id = r.id
           join workspace w on w.id = r.workspace_id
          where r.workspace_id = $1 and r.status = 'posted' and r.posted_at is not null
          group by r.id, r.year, r.month, r.posted_at, w.timezone",
        local_day("r.posted_at")
    )))
    .bind(workspace_id)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(
            |(id, year, month, posted_on, gross, deductions, net)| PayRunEvent {
                id,
                year: i64::from(year),
                month: i64::from(month),
                gross,
                deductions,
                net,
                posted_on,
            },
        )
        .collect())
}

/// Everything the journal of a period is made from.
pub(super) async fn journal_events(
    conn: &mut PgConnection,
    workspace_id: &str,
    period: &Period,
) -> Result<Events, sqlx::Error> {
    Ok(Events {
        charges: charges(conn, workspace_id, period).await?,
        payments: payments(conn, workspace_id, period).await?,
        refunds: refunds(conn, workspace_id).await?,
        runs: pay_runs(conn, workspace_id).await?,
    })
}
