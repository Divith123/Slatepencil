//! Reading the money: every movement in the wallets, and the wallets with their balances.

use axum::{Json, extract::State};
use domain_core::names::full_name;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::canteen::{
    model::{LEDGER_SELECT, LedgerRow, WalletLine},
    policy::CanteenView,
    request::input,
    wallets::wallet::spent_on,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Page, PageBounds, Params, like_pattern, search_text},
    shared::workspace_now,
    state::AppState,
};

/// A page of the ledger.
#[derive(Debug, Serialize, ToSchema)]
pub struct WalletLedger {
    /// Lines, newest first.
    pub entries: Vec<WalletLine>,
    /// How many match in all.
    pub total: i64,
}

/// A student's wallet.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentWallet {
    /// The student.
    pub student_id: String,
    /// Their name.
    pub name: String,
    /// Their admission number.
    pub admission_number: String,
    /// Their class.
    pub class_name: String,
    /// What the wallet holds (minor units).
    pub balance: i64,
    /// The most that may be spent in a day, or none.
    pub daily_limit: Option<i64>,
    /// What was spent today and not refunded (minor units).
    pub spent_today: i64,
}

/// A page of wallets.
#[derive(Debug, Serialize, ToSchema)]
pub struct StudentWalletList {
    /// Wallets, the most recently used first.
    pub wallets: Vec<StudentWallet>,
    /// How many match in all.
    pub total: i64,
    /// What the matching wallets hold together (minor units).
    pub held: i64,
}

/// Every movement of money in the wallets, newest first.
#[utoipa::path(
    get,
    path = "/v1/canteen/ledger",
    tag = "canteen",
    params(
        ("studentId" = Option<String>, Query, description = "One student's wallet"),
        ("day" = Option<String>, Query, description = "YYYY-MM-DD"),
        ("kind" = Option<String>, Query, description = "topup, purchase, refund, plan or adjustment"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = WalletLedger),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn ledger(
    State(state): State<AppState>,
    access: Permitted<CanteenView>,
    params: Params,
) -> Result<Json<WalletLedger>, AppError> {
    let query = input::query(&params, input::ledger_query)?;
    let day = input::real_day(&query)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let filter = "l.workspace_id = $1 and ($2::date is null or l.day = $2::date)
        and ($3::text is null or l.kind = $3) and ($4::text is null or w.student_id = $4)";
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let rows: Vec<LedgerRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{LEDGER_SELECT} where {filter} order by l.seq desc limit $5 offset $6"
    )))
    .bind(&access.workspace_id)
    .bind(day)
    .bind(query.text("kind"))
    .bind(query.text("studentId"))
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from canteen_ledger l join canteen_wallet w on w.id = l.wallet_id where {filter}"
    )))
    .bind(&access.workspace_id)
    .bind(day)
    .bind(query.text("kind"))
    .bind(query.text("studentId"))
    .fetch_one(conn)
    .await?;
    Ok(Json(WalletLedger {
        entries: rows.into_iter().map(WalletLine::from).collect(),
        total,
    }))
}

#[derive(FromRow)]
struct WalletRow {
    student_id: String,
    first_name: String,
    last_name: String,
    admission_number: Option<String>,
    class_name: Option<String>,
    balance: i64,
    daily_limit: Option<i64>,
}

/// Wallets that have been used, with their balances; find one by name or number.
#[utoipa::path(
    get,
    path = "/v1/canteen/wallets",
    tag = "canteen",
    params(
        ("q" = Option<String>, Query, description = "Part of a name or admission number (at most 80 characters)"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = StudentWalletList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn wallets(
    State(state): State<AppState>,
    access: Permitted<CanteenView>,
    params: Params,
) -> Result<Json<StudentWalletList>, AppError> {
    let query = input::query(&params, input::wallets_query)?;
    let text = search_text(query.text("q"));
    let pattern = (!text.is_empty()).then(|| like_pattern(&text));
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let filter = "w.workspace_id = $1 and ($2::text is null
        or lower(concat_ws(' ', s.first_name, s.last_name)) like $2
        or lower(coalesce(s.admission_number, '')) like $2)";
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let day = workspace_now::today(conn, &access.workspace_id).await?;
    let rows: Vec<WalletRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select w.student_id, s.first_name, s.last_name, s.admission_number, c.name as class_name,
                w.balance, w.daily_limit
           from canteen_wallet w
           join student s on s.id = w.student_id
           left join school_class c on c.id = s.class_id
          where {filter}
          order by w.updated_at desc, s.first_name, w.id limit $3 offset $4"
    )))
    .bind(&access.workspace_id)
    .bind(&pattern)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let (total, held): (i64, i64) = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select count(*), coalesce(sum(w.balance), 0)::bigint
           from canteen_wallet w join student s on s.id = w.student_id where {filter}"
    )))
    .bind(&access.workspace_id)
    .bind(&pattern)
    .fetch_one(&mut *conn)
    .await?;
    let ids: Vec<String> = rows.iter().map(|r| r.student_id.clone()).collect();
    let spent = spent_on(conn, &access.workspace_id, &ids, &day).await?;
    let wallets = rows
        .into_iter()
        .map(|row| StudentWallet {
            name: full_name(&row.first_name, Some(&row.last_name)),
            admission_number: row.admission_number.unwrap_or_default(),
            class_name: row.class_name.unwrap_or_default(),
            balance: row.balance,
            daily_limit: row.daily_limit,
            spent_today: spent.get(&row.student_id).copied().unwrap_or(0),
            student_id: row.student_id,
        })
        .collect();
    Ok(Json(StudentWalletList {
        wallets,
        total,
        held,
    }))
}
