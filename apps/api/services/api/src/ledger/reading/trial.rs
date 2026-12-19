//! The trial balance.

use std::collections::HashMap;

use api_contract::ApiError;
use axum::{Json, extract::State};
use persistence::{
    ledger::{self, accounts},
    tenant::TenantTx,
};

use crate::ledger::{
    dto::{LedgerTrialBalance, LedgerTrialRow, LedgerTrialTotal},
    input,
};
use crate::{
    accounting::AccountingView, error::AppError, extract::access::Permitted, http::Params,
    state::AppState,
};

/// A column total as the wire carries it. A total no client can hold exactly is a bug to see, not a
/// figure to cut short.
fn whole(value: i128) -> Result<i64, AppError> {
    i64::try_from(value).map_err(|_| {
        tracing::error!(%value, "a trial balance column does not fit in 64 bits");
        AppError(ApiError::Internal)
    })
}

/// Every account's net position at the end of a day (or all that is posted), and whether the two
/// columns agree.
#[utoipa::path(
    get,
    path = "/v1/ledger/trial-balance",
    tag = "ledger",
    params(("asOf" = Option<String>, Query, description = "Count entries dated on or before this day, YYYY-MM-DD (default: everything posted)")),
    responses(
        (status = 200, body = LedgerTrialBalance),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::ledger) async fn handler(
    State(state): State<AppState>,
    access: Permitted<AccountingView>,
    params: Params,
) -> Result<Json<LedgerTrialBalance>, AppError> {
    let as_of = input::as_of(&params)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let trial = ledger::trial_balance(conn, workspace, as_of.as_deref()).await?;
    let names: HashMap<String, _> = accounts::list(conn, workspace)
        .await?
        .into_iter()
        .map(|account| (account.id.to_string(), account))
        .collect();
    let rows = trial
        .rows()
        .iter()
        .map(|row| {
            let account = names.get(row.account.as_str());
            LedgerTrialRow {
                account_id: row.account.to_string(),
                code: account.map_or_default(|a| a.code.clone()),
                name: account.map_or_default(|a| a.name.clone()),
                kind: account.map_or_default(|a| a.kind.as_str().to_owned()),
                currency: row.currency.to_string(),
                debit_balance: row.debit_balance,
                credit_balance: row.credit_balance,
            }
        })
        .collect();
    let totals = trial
        .column_totals()
        .into_iter()
        .map(|(currency, (debit, credit))| {
            Ok(LedgerTrialTotal {
                currency: currency.to_string(),
                debit: whole(debit)?,
                credit: whole(credit)?,
            })
        })
        .collect::<Result<Vec<_>, AppError>>()?;
    Ok(Json(LedgerTrialBalance {
        as_of,
        balanced: trial.is_balanced(),
        rows,
        totals,
    }))
}
