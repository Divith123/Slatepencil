//! Posted pay runs in the books.
//!
//! A run posts once, when it is posted, under `payroll.run:<id>:1`: the month's gross pay is an
//! expense, what staff are owed and what was held back are both owed to someone. The entry holds
//! the run's totals only, so nobody who can read the books learns one person's pay (the fee desk's
//! journal makes the same promise). The `:1` is the group; a run is one group because its lines
//! are totals, far below the 200 lines an entry may hold.

use domain_finance::ledger::Net;
use persistence::ledger::Posted;
use sqlx::PgConnection;

use crate::ledger::{
    entry::books::Books,
    entry::draft::{Fact, memo, post_once},
};
use crate::{accounting::events::local_day, error::AppError, extract::access::Access};

/// A posted run as the books need it.
#[derive(Debug, sqlx::FromRow)]
pub(in crate::ledger) struct RunRow {
    pub(in crate::ledger) id: String,
    year: i32,
    month: i32,
    day: String,
    gross: i64,
    deductions: i64,
    posted_by_id: Option<String>,
}

pub(in crate::ledger) async fn runs(
    conn: &mut PgConnection,
    workspace: &str,
    ids: &[String],
) -> Result<Vec<RunRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select r.id, r.year, r.month, {day} as day,
                coalesce(sum(s.gross), 0)::int8 as gross, coalesce(sum(s.deductions), 0)::int8 as deductions,
                r.posted_by_id
           from pay_run r
           join workspace w on w.id = r.workspace_id
           left join payslip s on s.run_id = r.id
          where r.workspace_id = $1 and r.id = any($2) and r.status = 'posted' and r.posted_at is not null
          group by r.id, r.year, r.month, r.posted_at, r.posted_by_id, w.timezone
          order by r.id",
        day = local_day("r.posted_at")
    )))
    .bind(workspace)
    .bind(ids)
    .fetch_all(conn)
    .await
}

pub(in crate::ledger) async fn post_run(
    conn: &mut PgConnection,
    books: &Books,
    row: &RunRow,
) -> Result<Option<Posted>, AppError> {
    let fact = Fact {
        kind: "payroll.run",
        id: &row.id,
        key: format!("payroll.run:{}:1", row.id),
        date: &row.day,
        memo: memo(&format!("Pay run {}-{:02}", row.year, row.month)),
        approval: Some(&row.id),
        actor: row.posted_by_id.as_deref(),
        policy: "payroll.v1",
    };
    let net = Net::payroll(row.gross, row.deductions, row.gross - row.deductions);
    post_once(conn, books, &fact, &net).await
}

/// A pay run was posted: the books take its totals.
///
/// Call it as the last step before the commit.
///
/// # Errors
///
/// A bug in the amounts, a key used for other figures, or the database error.
pub async fn run_posted(
    conn: &mut PgConnection,
    access: &Access,
    run_id: &str,
) -> Result<(), AppError> {
    let books = Books::open(conn, access).await?;
    for row in runs(conn, &books.workspace, &[run_id.to_owned()]).await? {
        post_run(conn, &books, &row).await?;
    }
    Ok(())
}
