//! Reading pay runs: the summaries a list shows and one run in full.

use std::collections::HashMap;

use api_contract::ApiError;
use domain_finance::payroll::staff_name;
use sqlx::{FromRow, PgConnection};

use crate::error::AppError;
use crate::payroll::{
    model::{PayRunDetail, PayRunSummary, Payslip, PayslipLine},
    shared::currency,
};

/// The columns of a summary; the totals come off the payslips.
const SUMMARY: &str = "select r.id, r.year, r.month, r.status,
        coalesce(t.people, 0)::bigint as people, coalesce(t.gross, 0)::bigint as gross,
        coalesce(t.deductions, 0)::bigint as deductions, coalesce(t.net, 0)::bigint as net,
        r.prepared_by_name, r.reviewed_by_name, r.approved_by_name, r.posted_by_name
   from pay_run r
   left join (select run_id, count(*) as people, sum(gross) as gross, sum(deductions) as deductions,
                     sum(net) as net from payslip group by run_id) t on t.run_id = r.id";

/// A page of runs, newest period first, and the payslips in all of this institution's runs.
pub(in crate::payroll) async fn page(
    conn: &mut PgConnection,
    workspace: &str,
    limit: i64,
    offset: i64,
) -> Result<(Vec<PayRunSummary>, i64), sqlx::Error> {
    let runs = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SUMMARY} where r.workspace_id = $1 order by r.year desc, r.month desc, r.id limit $2 offset $3"
    )))
    .bind(workspace)
    .bind(limit)
    .bind(offset)
    .fetch_all(&mut *conn)
    .await?;
    let total = sqlx::query_scalar(
        "select count(*) from payslip s join pay_run r on r.id = s.run_id where r.workspace_id = $1",
    )
    .bind(workspace)
    .fetch_one(conn)
    .await?;
    Ok((runs, total))
}

/// One run of this institution.
///
/// # Errors
///
/// 404 "That pay run is not on file."
pub(in crate::payroll) async fn summary(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<PayRunSummary, AppError> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SUMMARY} where r.workspace_id = $1 and r.id = $2"
    )))
    .bind(workspace)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| ApiError::not_found("That pay run is not on file.").into())
}

#[derive(FromRow)]
struct SlipRow {
    id: String,
    staff_id: String,
    first_name: String,
    last_name: String,
    gross: i32,
    deductions: i32,
    net: i32,
}

#[derive(FromRow)]
struct LineRow {
    slip_id: String,
    #[sqlx(flatten)]
    line: PayslipLine,
}

/// The payslips of a run with their rows, by the person's name.
pub(in crate::payroll) async fn slips(
    conn: &mut PgConnection,
    run: &PayRunSummary,
) -> Result<Vec<Payslip>, sqlx::Error> {
    let rows: Vec<SlipRow> = sqlx::query_as(
        "select s.id, s.staff_id, m.first_name, m.last_name, s.gross, s.deductions, s.net
           from payslip s join staff_member m on m.id = s.staff_id
          where s.run_id = $1 order by m.first_name, m.last_name, s.id",
    )
    .bind(&run.id)
    .fetch_all(&mut *conn)
    .await?;
    let ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
    let lines: Vec<LineRow> = sqlx::query_as(
        "select slip_id, id, kind, label, amount, added_by_name from payslip_line
          where slip_id = any($1) order by kind, label, id",
    )
    .bind(&ids)
    .fetch_all(conn)
    .await?;
    let mut by_slip: HashMap<String, Vec<PayslipLine>> = HashMap::new();
    for row in lines {
        by_slip.entry(row.slip_id).or_default().push(row.line);
    }
    Ok(rows
        .into_iter()
        .map(|row| Payslip {
            staff_name: staff_name(&row.first_name, &row.last_name),
            lines: by_slip.remove(&row.id).unwrap_or_default(),
            id: row.id,
            run_id: run.id.clone(),
            staff_id: row.staff_id,
            year: run.year,
            month: run.month,
            status: run.status.clone(),
            gross: row.gross,
            deductions: row.deductions,
            net: row.net,
        })
        .collect())
}

/// One run in full: its payslips with every row that made them.
///
/// # Errors
///
/// 404 "That pay run is not on file."
pub(in crate::payroll) async fn detail(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<PayRunDetail, AppError> {
    let run = summary(conn, workspace, id).await?;
    let payslips = slips(conn, &run).await?;
    let currency = currency(conn, workspace).await?;
    Ok(PayRunDetail {
        currency,
        run,
        payslips,
    })
}
