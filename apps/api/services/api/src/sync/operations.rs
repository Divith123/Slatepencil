//! `POST /v1/sync/operations`: the intents a device queued offline, applied or refused one by one.
//!
//! The device sends domain commands, not patches of records. The institution, the person and the
//! role come only from the verified session; the `institutionId` in an operation is checked against
//! it and never obeyed. Each operation is applied in its own transaction together with its receipt,
//! so an operation either has a receipt and its effect, or neither. A receipt is kept for good: the
//! same `opId` with the same content gets it back, with other content it is a conflict. Money,
//! payroll, published grades and every kind this API does not know are refused, never queued for
//! later.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_core::idempotency::{IdempotencyKey, payload_hash};
use persistence::tenant::TenantTx;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::{
    attendance::{RegisterSave, save_day_register},
    error::AppError,
    extract::{access::Access, kinds::Member},
    state::AppState,
};

/// The most operations one request carries.
const BATCH_MAX: usize = 100;

/// What a device asks for.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Operation {
    /// The device's id for this operation (8 to 64 of `A-Z a-z 0-9 . _ : -`).
    op_id: String,
    /// The named command, e.g. `attendance.mark.batch.v1`.
    kind: String,
    /// Must be the institution the session works in.
    institution_id: String,
    /// The record it is about.
    resource_id: String,
    /// The version of the record the device read.
    base_version: Option<i64>,
    /// The device's own order.
    client_sequence: i64,
    /// Operations that must have been accepted first.
    #[serde(default)]
    depends_on: Vec<String>,
    /// The command's fields.
    payload: Value,
}

/// A batch of operations.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Batch {
    /// In the device's order.
    operations: Vec<Operation>,
}

/// What became of one operation.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Receipt {
    /// The operation.
    pub op_id: String,
    /// `accepted`, `rejected` or `conflict`.
    pub outcome: String,
    /// Why, or what the server holds now.
    pub detail: Value,
    /// The record's version after the operation.
    pub server_revision: Option<i64>,
    /// This answer repeats an earlier one.
    pub replayed: bool,
}

/// The receipts of a batch.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Receipts {
    /// In the order sent.
    pub receipts: Vec<Receipt>,
}

enum Verdict {
    Accepted(Option<i64>, Value),
    Conflict(Value),
    Rejected(&'static str, String),
}

impl Verdict {
    fn rejected(code: &'static str, why: impl Into<String>) -> Self {
        Self::Rejected(code, why.into())
    }
}

/// The kinds that can never be applied from a device, however they are named.
const NEVER_OFFLINE: [&str; 8] = [
    "fees.",
    "payment",
    "refund",
    "payroll",
    "grade.",
    "exam.publish",
    "scholarship",
    "ledger",
];

async fn attendance(
    conn: &mut PgConnection,
    access: &Access,
    op: &Operation,
) -> Result<Verdict, AppError> {
    if !authz::roles::can(&access.role, "attendance.edit") {
        return Ok(Verdict::rejected(
            "forbidden",
            "Your role may not take attendance.",
        ));
    }
    let Some(fields) = op.payload.as_object() else {
        return Ok(Verdict::rejected(
            "invalid",
            "The payload is not an object.",
        ));
    };
    let mut body = fields.clone();
    body.insert("batchId".to_owned(), json!(op.op_id));
    if let Some(base) = op.base_version {
        body.insert("revision".to_owned(), json!(base));
    }
    match save_day_register(conn, access, &Value::Object(body)).await {
        Ok(RegisterSave::Done { replay, revision }) => Ok(Verdict::Accepted(
            Some(i64::from(revision)),
            json!({ "replay": replay }),
        )),
        Ok(RegisterSave::Stale { revision }) => Ok(Verdict::Conflict(json!({
            "code": "register-changed",
            "message": "The register changed after it was downloaded. Review it and send again.",
            "serverRevision": revision,
        }))),
        Err(AppError(
            error @ (ApiError::Invalid { .. } | ApiError::NotFound(_) | ApiError::Forbidden(_)),
        )) => Ok(Verdict::rejected("invalid", problem_text(&error))),
        Err(other) => Err(other),
    }
}

fn problem_text(error: &ApiError) -> String {
    serde_json::to_value(error.problem(""))
        .ok()
        .and_then(|v| v.get("detail").and_then(Value::as_str).map(str::to_owned))
        .unwrap_or_else(|| "The operation could not be applied.".to_owned())
}

async fn dispatch(
    conn: &mut PgConnection,
    access: &Access,
    op: &Operation,
) -> Result<Verdict, AppError> {
    if NEVER_OFFLINE
        .iter()
        .any(|stem| op.kind.starts_with(stem) || op.kind.contains(stem))
    {
        return Ok(Verdict::rejected(
            "offline_not_allowed",
            "That is never applied from a device; do it online.",
        ));
    }
    match op.kind.as_str() {
        "attendance.mark.batch.v1" => attendance(conn, access, op).await,
        _ => Ok(Verdict::rejected(
            "unknown_operation",
            "The server does not know that operation.",
        )),
    }
}

#[derive(FromRow)]
struct Stored {
    payload_hash: String,
    outcome: String,
    detail: Value,
    server_revision: Option<i64>,
}

fn receipt_of(op_id: &str, stored: Stored, replayed: bool) -> Receipt {
    Receipt {
        op_id: op_id.to_owned(),
        outcome: stored.outcome,
        detail: stored.detail,
        server_revision: stored.server_revision,
        replayed,
    }
}

async fn stored(
    conn: &mut PgConnection,
    workspace: &str,
    op_id: &str,
) -> Result<Option<Stored>, sqlx::Error> {
    sqlx::query_as(
        "select payload_hash, outcome, detail, server_revision from operation_receipt
          where workspace_id = $1 and op_id = $2",
    )
    .bind(workspace)
    .bind(op_id)
    .fetch_optional(conn)
    .await
}

/// What the server makes of an operation it has not seen before.
async fn decide(
    conn: &mut PgConnection,
    access: &Access,
    op: &Operation,
) -> Result<Verdict, AppError> {
    if op.institution_id != access.workspace_id {
        return Ok(Verdict::rejected(
            "institution_mismatch",
            "That is not the institution you are working in.",
        ));
    }
    for dependency in &op.depends_on {
        let met = stored(conn, &access.workspace_id, dependency).await?;
        if met.is_none_or(|r| r.outcome != "accepted") {
            return Ok(Verdict::rejected(
                "dependency_failed",
                format!("{dependency} was not accepted."),
            ));
        }
    }
    dispatch(conn, access, op).await
}

async fn apply(state: &AppState, access: &Access, op: &Operation) -> Result<Receipt, AppError> {
    if IdempotencyKey::parse(&op.op_id).is_err() {
        return Ok(Receipt {
            op_id: op.op_id.chars().take(64).collect(),
            outcome: "rejected".to_owned(),
            detail: json!({ "code": "invalid_op_id", "message": "That operation id is not in a usable form." }),
            server_revision: None,
            replayed: false,
        });
    }
    let hash = payload_hash(&json!({
        "kind": op.kind, "resourceId": op.resource_id, "baseVersion": op.base_version, "payload": op.payload,
    }));
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    if let Some(earlier) = stored(conn, &access.workspace_id, &op.op_id).await? {
        return Ok(if earlier.payload_hash == hash {
            receipt_of(&op.op_id, earlier, true)
        } else {
            Receipt {
                op_id: op.op_id.clone(),
                outcome: "conflict".to_owned(),
                detail: json!({ "code": "op_id_reused", "message": "That operation id was used for different content." }),
                server_revision: None,
                replayed: false,
            }
        });
    }
    let verdict = decide(conn, access, op).await?;
    let (outcome, detail, revision) = match verdict {
        Verdict::Accepted(revision, detail) => ("accepted", detail, revision),
        Verdict::Conflict(detail) => ("conflict", detail, None),
        Verdict::Rejected(code, message) => (
            "rejected",
            json!({ "code": code, "message": message }),
            None,
        ),
    };
    sqlx::query(
        "insert into operation_receipt (workspace_id, subject_id, op_id, kind, payload_hash, outcome, detail, server_revision)
         values ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(&access.workspace_id)
    .bind(&access.user.id)
    .bind(&op.op_id)
    .bind(&op.kind)
    .bind(&hash)
    .bind(outcome)
    .bind(&detail)
    .bind(revision)
    .execute(&mut *conn)
    .await?;
    tx.commit().await?;
    Ok(Receipt {
        op_id: op.op_id.clone(),
        outcome: outcome.to_owned(),
        detail,
        server_revision: revision,
        replayed: false,
    })
}

/// Applies a batch of queued operations in the device's order.
#[utoipa::path(
    post,
    path = "/v1/sync/operations",
    tag = "sync",
    request_body = Batch,
    responses(
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 200, body = Receipts),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn submit(
    State(state): State<AppState>,
    Member(access): Member,
    Json(batch): Json<Batch>,
) -> Result<Json<Receipts>, AppError> {
    if batch.operations.is_empty() || batch.operations.len() > BATCH_MAX {
        return Err(
            ApiError::invalid(format!("Send between 1 and {BATCH_MAX} operations.")).into(),
        );
    }
    let mut ordered: Vec<&Operation> = batch.operations.iter().collect();
    ordered.sort_by_key(|op| op.client_sequence);
    let mut receipts = Vec::with_capacity(ordered.len());
    for op in ordered {
        receipts.push(apply(&state, &access, op).await?);
    }
    Ok(Json(Receipts { receipts }))
}

/// The receipt of one operation, for a device that lost the answer: it asks here before it ever
/// sends the operation again.
#[utoipa::path(
    get,
    path = "/v1/sync/operations/{opId}",
    tag = "sync",
    params(("opId" = String, Path, description = "The device's id for the operation")),
    responses(
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 200, body = Receipt),
        (status = 404, description = "No receipt: the operation never arrived", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn receipt(
    State(state): State<AppState>,
    Member(access): Member,
    Path(op_id): Path<String>,
) -> Result<Json<Receipt>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let found = stored(tx.conn(), &access.workspace_id, &op_id).await?;
    tx.commit().await?;
    let found =
        found.ok_or_else(|| ApiError::not_found("There is no receipt for that operation."))?;
    Ok(Json(receipt_of(&op_id, found, true)))
}
