//! Correcting a posted entry.
//!
//! A posted entry is never edited. A correction is a new entry that mirrors it and points at it, and
//! an entry is corrected at most once. Sending the same correction again (same `Idempotency-Key`)
//! answers with the entry it made; anyone else asking for a second correction of the same entry is
//! refused.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
};
use domain_core::idempotency::{IdempotencyKey, payload_hash};
use domain_finance::ledger::{JournalId, LedgerError, ReversalDraft, reverse};
use persistence::{
    ledger::{self, PostError},
    tenant::TenantTx,
};
use serde_json::json;
use uuid::Uuid;

use crate::ledger::{
    dto::LedgerJournalDetail,
    entry::draft::memo,
    input::{self, Reversal},
    policy::AccountingDelete,
    reading::view::detail,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    fees::request::replay::{earlier_attempt, remember},
    http::{JsonBody, record_id},
    shared::activity::{self, Entry, esc},
    shared::workspace_now,
    state::AppState,
};

const OPERATION: &str = "ledger.journal.reverse";

/// Why the correction was not made.
enum Stopped {
    Failed(AppError),
    /// The entry has a correction already, or the key meets one a moment earlier.
    Taken,
}

impl<E: Into<AppError>> From<E> for Stopped {
    fn from(error: E) -> Self {
        Self::Failed(error.into())
    }
}

fn already() -> AppError {
    ApiError::conflict(
        "already-reversed",
        "That entry has already been corrected. Corrections are made once.",
    )
    .into()
}

fn fingerprint(id: &str, ask: &Reversal) -> String {
    payload_hash(&json!({"entry": id, "reason": ask.reason, "ledgerDate": ask.ledger_date}))
}

async fn write(
    state: &AppState,
    access: &Access,
    id: &str,
    ask: &Reversal,
    key: Option<&IdempotencyKey>,
) -> Result<LedgerJournalDetail, Stopped> {
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, workspace).await?;
    let original = ledger::journal(conn, workspace, id)
        .await?
        .ok_or_else(|| ApiError::not_found("That entry was not found."))?;
    if ledger::reversed_by(conn, workspace, id).await?.is_some() {
        return Err(Stopped::Taken);
    }
    let date = ask.ledger_date.clone().unwrap_or(today.clone());
    if date.as_str() < original.journal.ledger_date.as_str() {
        return Err(ApiError::invalid(
            "A correction cannot be dated before the entry it corrects.",
        )
        .into());
    }
    if date > today {
        return Err(ApiError::invalid("A correction cannot be dated in the future.").into());
    }
    let undo = reverse(
        &original.journal,
        ReversalDraft {
            id: JournalId::parse(&Uuid::new_v4().to_string())?,
            ledger_date: date,
            idempotency_key: format!("rev:{id}"),
            actor: crate::ledger::entry::draft::token(&access.member_id),
            approval: None,
            policy_version: "ledger.v1".to_owned(),
            memo: memo(&format!(
                "Correction of {}: {}",
                original.journal.memo, ask.reason
            )),
        },
    )
    .map_err(|error| match error {
        LedgerError::ReversalOfReversal => AppError(ApiError::conflict(
            "reversal-of-reversal",
            error.to_string(),
        )),
        other => other.into(),
    })?;
    activity::log(
        conn,
        access,
        &Entry {
            target_type: "ledger_journal",
            target_id: id,
            kind: "ledger.journal.reversed",
            summary: format!("corrected entry {}: {}", original.seq, esc(&ask.reason)),
            details: json!({"entryId": id, "reversalId": undo.id.as_str()}),
        },
    )
    .await?;
    if let Some(key) = key {
        remember(
            conn,
            workspace,
            OPERATION,
            key,
            &fingerprint(id, ask),
            ("ledger_journal", undo.id.as_str()),
        )
        .await?;
    }
    let posted = match ledger::post(conn, &undo).await {
        Ok(posted) if !posted.replayed => posted,
        Ok(_) | Err(PostError::KeyReused { .. }) => return Err(Stopped::Taken),
        Err(other) => return Err(other.into()),
    };
    let made = detail(conn, workspace, &posted.journal_id)
        .await?
        .ok_or(ApiError::Internal)?;
    tx.commit().await?;
    Ok(made)
}

async fn earlier(
    state: &AppState,
    access: &Access,
    key: &IdempotencyKey,
    print: &str,
) -> Result<Option<String>, AppError> {
    earlier_attempt(
        &state.pool,
        &access.workspace_id,
        OPERATION,
        key,
        print,
        "correction",
    )
    .await
}

async fn replayed(state: &AppState, access: &Access, reversal: &str) -> Result<Response, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let found = detail(tx.conn(), &access.workspace_id, reversal)
        .await?
        .ok_or(ApiError::Internal)?;
    let mut response = Json(found).into_response();
    response
        .headers_mut()
        .insert("idempotent-replay", HeaderValue::from_static("true"));
    Ok(response)
}

/// Correct a posted entry by posting its mirror.
///
/// An entry is corrected once; a correction cannot itself be corrected (post a new entry instead).
/// Send an `Idempotency-Key` so a retry after a timeout answers with the correction it made (200
/// with `Idempotent-Replay: true`); anyone else asking again is told it has been corrected (409).
/// This changes the books only: the fee, payroll or canteen record the entry came from is not
/// touched, so void a receipt in the fee desk instead of correcting its entry here.
#[utoipa::path(
    post,
    path = "/v1/ledger/journal/{id}/reverse",
    tag = "ledger",
    params(
        ("id" = String, Path, description = "The entry to correct"),
        ("Idempotency-Key" = Option<String>, Header, description = "8 to 64 of A-Z a-z 0-9 . _ : -"),
    ),
    request_body(content = Value, description = "reason (3 to 200 characters), ledgerDate? (YYYY-MM-DD, not before the entry and not in the future; today by default)"),
    responses(
        (status = 201, description = "Corrected", body = LedgerJournalDetail),
        (status = 200, description = "A retry of a correction that had already landed", body = LedgerJournalDetail),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such entry in this institution", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Already corrected, itself a correction, or the key was used for another request", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::ledger) async fn handler(
    State(state): State<AppState>,
    access: Permitted<AccountingDelete>,
    Path(id): Path<String>,
    headers: HeaderMap,
    JsonBody(body): JsonBody,
) -> Result<Response, AppError> {
    record_id(&id)?;
    let ask = input::reversal_body(&body)?;
    let key = headers
        .get("idempotency-key")
        .and_then(|v| v.to_str().ok())
        .map(IdempotencyKey::parse)
        .transpose()
        .map_err(|e| ApiError::invalid(e.to_string()))?;
    let print = fingerprint(&id, &ask);
    if let Some(key) = &key
        && let Some(reversal) = earlier(&state, &access, key, &print).await?
    {
        return replayed(&state, &access, &reversal).await;
    }
    match write(&state, &access, &id, &ask, key.as_ref()).await {
        Ok(made) => Ok((StatusCode::CREATED, Json(made)).into_response()),
        Err(Stopped::Failed(error)) => Err(error),
        Err(Stopped::Taken) => {
            if let Some(key) = &key
                && let Some(reversal) = earlier(&state, &access, key, &print).await?
            {
                return replayed(&state, &access, &reversal).await;
            }
            Err(already())
        }
    }
}
