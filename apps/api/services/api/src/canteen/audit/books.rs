//! Checking the canteen's books against themselves, and the canteen's log.
//!
//! The balance of a wallet is meant to be the sum of its ledger; the ledger is meant to be a chain,
//! each line's balance following the one before; every order that cost something is meant to have
//! exactly one charge for exactly its total, and every refund one matching line. Nothing here
//! changes anything: it reads, and says where the books disagree. A clean answer is the proof that
//! no wallet holds money the ledger cannot explain.

use axum::{Json, extract::State};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::canteen::{model::ISO, policy::WalletsView, request::input};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Page, PageBounds, Params},
    shared::workspace_now,
    state::AppState,
};

/// A line of the canteen's log.
#[derive(Debug, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct CanteenEvent {
    /// The line.
    pub id: String,
    /// When it was written.
    pub at: String,
    /// What kind of event.
    pub kind: String,
    /// What happened, in a sentence.
    pub summary: String,
    /// Who did it.
    pub actor_name: String,
}

/// A page of the canteen's log.
#[derive(Debug, Serialize, ToSchema)]
pub struct CanteenEventList {
    /// Events, newest first.
    pub events: Vec<CanteenEvent>,
    /// How many match in all.
    pub total: i64,
}

/// Where the books disagree with themselves. `recorded` is what the record says and `expected` what
/// the rest of the books make of it; the screen writes the sentence. An `expected` of none means
/// the other side is missing altogether.
#[derive(Debug, Serialize, ToSchema)]
pub struct BookProblem {
    /// `wallet_total`, `ledger_chain`, `order_without_charge`, `charge_mismatch`, `refund_mismatch`
    /// or `plan_mismatch`.
    pub kind: &'static str,
    /// The student, order or plan it is about.
    pub subject: String,
    /// What the record says (minor units).
    pub recorded: i64,
    /// What the rest of the books make of it (minor units).
    pub expected: Option<i64>,
}

/// What came in and went out on the day, by kind of line.
#[derive(Debug, Serialize, ToSchema)]
pub struct DayMovement {
    /// `topup`, `purchase`, `refund`, `plan` or `adjustment`.
    pub kind: String,
    /// How many lines.
    pub count: i64,
    /// Their sum (minor units).
    pub amount: i64,
}

/// Top-ups of the day by way of payment.
#[derive(Debug, Serialize, ToSchema)]
pub struct TopupMethodTotal {
    /// How it was paid.
    pub method: String,
    /// How many top-ups.
    pub count: i64,
    /// Their sum (minor units).
    pub amount: i64,
}

/// A day's movements, and whether the books agree.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct WalletReconciliation {
    /// The day.
    pub day: String,
    /// What came in and went out on the day, by kind of line.
    pub movements: Vec<DayMovement>,
    /// Top-ups of the day by way of payment, so the cash taken can be counted against the till.
    pub topups_by_method: Vec<TopupMethodTotal>,
    /// What the canteen owes in wallets right now (minor units).
    pub held: i64,
    /// How many wallets there are.
    pub wallets: i64,
    /// Where the books disagree; empty when they agree.
    pub problems: Vec<BookProblem>,
}

fn who(first: &str, last: &str) -> String {
    format!("{first} {last}")
        .trim_matches(domain_core::text::is_js_space)
        .to_owned()
}

async fn wallet_problems(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<Vec<BookProblem>, sqlx::Error> {
    let rows: Vec<(String, String, i64, i64)> = sqlx::query_as(
        "select s.first_name, s.last_name, w.balance, coalesce(sum(l.delta), 0)::bigint as total
           from canteen_wallet w
           join student s on s.id = w.student_id
           left join canteen_ledger l on l.wallet_id = w.id
          where w.workspace_id = $1
          group by w.id, s.first_name, s.last_name
         having w.balance <> coalesce(sum(l.delta), 0)",
    )
    .bind(workspace)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(first, last, balance, total)| BookProblem {
            kind: "wallet_total",
            subject: who(&first, &last),
            recorded: balance,
            expected: Some(total),
        })
        .collect())
}

async fn chain_problems(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<Vec<BookProblem>, sqlx::Error> {
    let rows: Vec<(String, String, i64, i64, i64)> = sqlx::query_as(
        "select s.first_name, s.last_name, x.seq, x.balance_after, x.running::bigint
           from (
             select l.wallet_id, l.seq, l.balance_after,
                    sum(l.delta) over (partition by l.wallet_id order by l.seq) as running
               from canteen_ledger l where l.workspace_id = $1
           ) x
           join canteen_wallet w on w.id = x.wallet_id
           join student s on s.id = w.student_id
          where x.balance_after <> x.running
          order by x.seq limit 50",
    )
    .bind(workspace)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(first, last, seq, after, running)| BookProblem {
            kind: "ledger_chain",
            subject: format!("{}, line {seq}", who(&first, &last)),
            recorded: after,
            expected: Some(running),
        })
        .collect())
}

async fn charge_problems(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<Vec<BookProblem>, sqlx::Error> {
    let rows: Vec<(i32, i64, Option<i64>)> = sqlx::query_as(
        "select o.number, o.total, p.delta
           from canteen_order o
           left join canteen_ledger p on p.order_id = o.id and p.kind = 'purchase'
          where o.workspace_id = $1
            and ((o.total > 0 and (p.id is null or -p.delta <> o.total))
              or (o.total = 0 and p.id is not null))
          order by o.number limit 50",
    )
    .bind(workspace)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(number, total, delta)| BookProblem {
            kind: if delta.is_none() {
                "order_without_charge"
            } else {
                "charge_mismatch"
            },
            subject: format!("Order {number}"),
            recorded: total,
            expected: delta.map(|d| -d),
        })
        .collect())
}

async fn refund_problems(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<Vec<BookProblem>, sqlx::Error> {
    let rows: Vec<(i32, i64, Option<i64>)> = sqlx::query_as(
        "select o.number, o.total, r.delta
           from canteen_order o
           left join canteen_ledger r on r.order_id = o.id and r.kind = 'refund'
          where o.workspace_id = $1
            and ((o.status = 'refunded' and o.total > 0 and (r.id is null or r.delta <> o.total))
              or (o.status = 'paid' and r.id is not null)
              or (o.status = 'refunded' and o.total = 0 and r.id is not null))
          order by o.number limit 50",
    )
    .bind(workspace)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(number, total, delta)| BookProblem {
            kind: "refund_mismatch",
            subject: format!("Order {number}"),
            recorded: total,
            expected: delta,
        })
        .collect())
}

async fn plan_problems(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<Vec<BookProblem>, sqlx::Error> {
    let rows: Vec<(String, i64, Option<i64>)> = sqlx::query_as(
        "select e.plan_name, e.price, p.delta
           from canteen_enrolment e
           left join canteen_ledger p on p.enrolment_id = e.id and p.kind = 'plan'
           left join canteen_ledger r on r.enrolment_id = e.id and r.kind = 'refund'
          where e.workspace_id = $1
            and (p.id is null or -p.delta <> e.price
              or (r.id is not null and (e.status <> 'cancelled' or r.delta <> e.price)))
          limit 50",
    )
    .bind(workspace)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(name, price, delta)| BookProblem {
            kind: "plan_mismatch",
            subject: name,
            recorded: price,
            expected: delta.map(|d| -d),
        })
        .collect())
}

async fn problems(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<Vec<BookProblem>, sqlx::Error> {
    let mut all = wallet_problems(conn, workspace).await?;
    all.extend(chain_problems(conn, workspace).await?);
    all.extend(charge_problems(conn, workspace).await?);
    all.extend(refund_problems(conn, workspace).await?);
    all.extend(plan_problems(conn, workspace).await?);
    Ok(all)
}

/// A day's movements by kind of line, the top-ups by way of payment, what the wallets hold, and
/// where the books disagree with themselves.
#[utoipa::path(
    get,
    path = "/v1/wallets/reconciliation",
    tag = "canteen",
    params(("day" = Option<String>, Query, description = "YYYY-MM-DD; today by default")),
    responses(
        (status = 200, body = WalletReconciliation),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn reconciliation(
    State(state): State<AppState>,
    access: Permitted<WalletsView>,
    params: Params,
) -> Result<Json<WalletReconciliation>, AppError> {
    let query = input::query(&params, input::day_query)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let day = match input::real_day(&query)? {
        Some(day) => day.to_owned(),
        None => workspace_now::today(conn, &access.workspace_id).await?,
    };
    let movements: Vec<(String, i64, i64)> = sqlx::query_as(
        "select kind, count(*), coalesce(sum(delta), 0)::bigint from canteen_ledger
          where workspace_id = $1 and day = $2::date group by kind order by kind",
    )
    .bind(&access.workspace_id)
    .bind(&day)
    .fetch_all(&mut *conn)
    .await?;
    let by_method: Vec<(Option<String>, i64, i64)> = sqlx::query_as(
        "select method, count(*), coalesce(sum(delta), 0)::bigint from canteen_ledger
          where workspace_id = $1 and day = $2::date and kind = 'topup' group by method order by method",
    )
    .bind(&access.workspace_id)
    .bind(&day)
    .fetch_all(&mut *conn)
    .await?;
    let (wallets, held): (i64, i64) = sqlx::query_as(
        "select count(*), coalesce(sum(balance), 0)::bigint from canteen_wallet where workspace_id = $1",
    )
    .bind(&access.workspace_id)
    .fetch_one(&mut *conn)
    .await?;
    let problems = problems(conn, &access.workspace_id).await?;
    Ok(Json(WalletReconciliation {
        day,
        movements: movements
            .into_iter()
            .map(|(kind, count, amount)| DayMovement {
                kind,
                count,
                amount,
            })
            .collect(),
        topups_by_method: by_method
            .into_iter()
            .map(|(method, count, amount)| TopupMethodTotal {
                method: method.unwrap_or_else(|| "other".to_owned()),
                count,
                amount,
            })
            .collect(),
        held,
        wallets,
        problems,
    }))
}

/// The canteen's log, newest first: refusals, refunds, corrections and changes. It is only ever
/// read: nothing edits or deletes a line of it.
#[utoipa::path(
    get,
    path = "/v1/wallets/log",
    tag = "canteen",
    params(
        ("kind" = Option<String>, Query, description = "One kind of event"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = CanteenEventList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn log(
    State(state): State<AppState>,
    access: Permitted<WalletsView>,
    params: Params,
) -> Result<Json<CanteenEventList>, AppError> {
    let query = input::query(&params, input::log_query)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let events = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select id, to_char(at, {ISO}) as at, kind, summary, actor_name from canteen_event
          where workspace_id = $1 and ($2::text is null or kind = $2)
          order by seq desc limit $3 offset $4"
    )))
    .bind(&access.workspace_id)
    .bind(query.text("kind"))
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total = sqlx::query_scalar(
        "select count(*) from canteen_event where workspace_id = $1 and ($2::text is null or kind = $2)",
    )
    .bind(&access.workspace_id)
    .bind(query.text("kind"))
    .fetch_one(conn)
    .await?;
    Ok(Json(CanteenEventList { events, total }))
}
