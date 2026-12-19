//! Reading the journal.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use persistence::tenant::TenantTx;

use crate::ledger::{
    dto::{LedgerJournalDetail, LedgerJournalPage, LedgerJournalRow},
    input,
    reading::view::{ROW_SELECT, detail},
};
use crate::{
    accounting::AccountingView,
    error::AppError,
    extract::access::Permitted,
    http::{Params, record_id},
    state::AppState,
};

/// The journal, oldest entry first, a page at a time.
///
/// Entries are numbered 1, 2, 3 without gaps in the order they were posted; ask for the next page
/// with the `nextAfterSeq` the last one gave.
#[utoipa::path(
    get,
    path = "/v1/ledger/journal",
    tag = "ledger",
    params(
        ("afterSeq" = Option<i64>, Query, description = "Only entries numbered after this one (default 0)"),
        ("from" = Option<String>, Query, description = "Only entries dated on or after this day, YYYY-MM-DD"),
        ("to" = Option<String>, Query, description = "Only entries dated on or before this day, YYYY-MM-DD"),
        ("sourceType" = Option<String>, Query, description = "Only entries about this kind of document, such as fee.payment"),
        ("sourceId" = Option<String>, Query, description = "Only entries about this document"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 50"),
    ),
    responses(
        (status = 200, body = LedgerJournalPage),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::ledger) async fn list(
    State(state): State<AppState>,
    access: Permitted<AccountingView>,
    params: Params,
) -> Result<Json<LedgerJournalPage>, AppError> {
    let filter = input::journal_filter(&params)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let mut journals: Vec<LedgerJournalRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{ROW_SELECT}
          where j.workspace_id = $1 and j.seq > $2
            and ($3::date is null or j.ledger_date >= $3::date)
            and ($4::date is null or j.ledger_date <= $4::date)
            and ($5::text is null or j.source_type = $5)
            and ($6::text is null or j.source_id = $6)
          order by j.seq limit $7"
    )))
    .bind(workspace)
    .bind(filter.after_seq)
    .bind(&filter.from)
    .bind(&filter.to)
    .bind(&filter.source_type)
    .bind(&filter.source_id)
    .bind(filter.limit + 1)
    .fetch_all(tx.conn())
    .await?;
    let more = i64::try_from(journals.len()).is_ok_and(|n| n > filter.limit);
    if more {
        journals.truncate(usize::try_from(filter.limit).unwrap_or(usize::MAX));
    }
    let next_after_seq = more.then(|| journals.last().map(|row| row.seq)).flatten();
    Ok(Json(LedgerJournalPage {
        journals,
        next_after_seq,
    }))
}

/// One entry with its lines.
#[utoipa::path(
    get,
    path = "/v1/ledger/journal/{id}",
    tag = "ledger",
    params(("id" = String, Path, description = "The entry")),
    responses(
        (status = 200, body = LedgerJournalDetail),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such entry in this institution", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::ledger) async fn one(
    State(state): State<AppState>,
    access: Permitted<AccountingView>,
    Path(id): Path<String>,
) -> Result<Json<LedgerJournalDetail>, AppError> {
    record_id(&id)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let found = detail(tx.conn(), workspace, &id).await?;
    found
        .map(Json)
        .ok_or_else(|| ApiError::not_found("That entry was not found.").into())
}
