//! The chart of accounts.

use api_contract::ApiError;
use axum::{
    Json,
    extract::State,
    http::{HeaderValue, StatusCode},
    response::{IntoResponse, Response},
};
use domain_finance::ledger::{
    Account, AccountId, AccountKind, Currency, WorkspaceId, is_reserved_code,
};
use persistence::{
    ledger::{PostError, accounts},
    tenant::TenantTx,
};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::ledger::{
    dto::{LedgerAccount, LedgerAccountList},
    input,
    policy::AccountingEdit,
    reading::view::account_view,
};
use crate::{
    accounting::AccountingView,
    error::{AppError, is_unique_violation},
    extract::access::{Access, Permitted},
    http::JsonBody,
    shared::activity::{self, Entry, esc},
    state::AppState,
};

/// The institution's chart of accounts: the ones the system opened and posts to, and the ones opened
/// by hand.
#[utoipa::path(
    get,
    path = "/v1/ledger/accounts",
    tag = "ledger",
    responses(
        (status = 200, body = LedgerAccountList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::ledger) async fn list(
    State(state): State<AppState>,
    access: Permitted<AccountingView>,
) -> Result<Json<LedgerAccountList>, AppError> {
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let currency: String = sqlx::query_scalar("select currency from workspace where id = $1")
        .bind(workspace)
        .fetch_one(&mut *conn)
        .await?;
    let accounts = accounts::list(conn, workspace).await?;
    Ok(Json(LedgerAccountList {
        currency,
        accounts: accounts.iter().map(account_view).collect(),
    }))
}

fn same(held: &Account, wanted: &Account) -> bool {
    held.name == wanted.name && held.kind == wanted.kind && held.currency == wanted.currency
}

/// What a person typed for a new account, checked as text.
struct Wanted {
    code: String,
    name: String,
    kind: AccountKind,
    currency: Option<String>,
}

async fn account_of(
    conn: &mut PgConnection,
    access: &Access,
    wanted: Wanted,
) -> Result<Account, AppError> {
    let currency = match wanted.currency {
        Some(text) => text,
        None => {
            sqlx::query_scalar("select currency from workspace where id = $1")
                .bind(&access.workspace_id)
                .fetch_one(&mut *conn)
                .await?
        }
    };
    let account = Account {
        id: AccountId::parse(&Uuid::new_v4().to_string())
            .map_err(|e| input::account_problem(&e))?,
        workspace_id: WorkspaceId::new(access.workspace_id.clone())
            .map_err(|_| ApiError::Internal)?,
        code: wanted.code,
        name: wanted.name,
        kind: wanted.kind,
        currency: Currency::parse(&currency).map_err(|e| input::account_problem(&e))?,
    };
    account.check().map_err(|e| input::account_problem(&e))?;
    Ok(account)
}

async fn opened(
    state: &AppState,
    access: &Access,
    wanted: Wanted,
) -> Result<(bool, LedgerAccount), AppError> {
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let wanted = account_of(conn, access, wanted).await?;
    if let Some(held) = accounts::find(conn, workspace, &wanted.code).await? {
        return if same(&held, &wanted) {
            Ok((true, account_view(&held)))
        } else {
            Err(taken())
        };
    }
    accounts::open(conn, &wanted)
        .await
        .map_err(|error| match error {
            PostError::Database(ref db) if is_unique_violation(db) => taken(),
            other => other.into(),
        })?;
    activity::log(
        conn,
        access,
        &Entry {
            target_type: "ledger_account",
            target_id: wanted.id.as_str(),
            kind: "ledger.account.opened",
            summary: format!(
                "opened the account {} {}",
                esc(&wanted.code),
                esc(&wanted.name)
            ),
            details: json!({"accountId": wanted.id.as_str(), "code": wanted.code}),
        },
    )
    .await?;
    tx.commit().await?;
    Ok((false, account_view(&wanted)))
}

fn taken() -> AppError {
    ApiError::conflict(
        "account-code-taken",
        "There is already an account with that code.",
    )
    .into()
}

/// Open an account of your own in the chart.
///
/// Codes the system uses for the accounts it posts to (`1000` to `5300`, and those followed by a
/// dot and a currency) are kept for it. Sending the same account again answers 200 with
/// `Idempotent-Replay: true`; the same code for a different account is a 409.
#[utoipa::path(
    post,
    path = "/v1/ledger/accounts",
    tag = "ledger",
    request_body(content = Value, description = "code, name, kind (asset, liability, equity, income or expense), currency? (the institution's by default)"),
    responses(
        (status = 201, description = "Opened", body = LedgerAccount),
        (status = 200, description = "That account is already open", body = LedgerAccount),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The code belongs to another account", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::ledger) async fn open(
    State(state): State<AppState>,
    access: Permitted<AccountingEdit>,
    JsonBody(body): JsonBody,
) -> Result<Response, AppError> {
    let kept = input::account_body(&body)?;
    let code = kept.text("code").unwrap_or_default().to_owned();
    if is_reserved_code(&code) {
        return Err(ApiError::invalid(
            "That code is kept for the accounts the system opens. Choose another.",
        )
        .into());
    }
    let wanted = Wanted {
        code,
        name: kept.text("name").unwrap_or_default().to_owned(),
        kind: input::kind_of(kept.text("kind").unwrap_or_default()).ok_or(ApiError::Internal)?,
        currency: kept
            .text("currency")
            .filter(|text| !text.is_empty())
            .map(str::to_owned),
    };
    let (replay, view) = opened(&state, &access, wanted).await?;
    let mut response = (
        if replay {
            StatusCode::OK
        } else {
            StatusCode::CREATED
        },
        Json(view),
    )
        .into_response();
    if replay {
        response
            .headers_mut()
            .insert("idempotent-replay", HeaderValue::from_static("true"));
    }
    Ok(response)
}
