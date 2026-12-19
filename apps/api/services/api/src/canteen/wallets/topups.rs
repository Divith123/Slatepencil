//! Putting money paid at the counter into a wallet.

use api_contract::ApiError;
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::PgConnection;
use utoipa::ToSchema;

use crate::canteen::{
    model::{WalletLine, find_student, ledger_entry},
    policy::CanteenEdit,
    request::input::{self, request_key},
    till::key::{header_key, recorded, remember, reused},
    wallets::wallet::{Movement, WalletRow, lock_wallet, post_movement},
};
use crate::{
    error::AppError, extract::access::Permitted, http::JsonBody, shared::workspace_now,
    state::AppState,
};

const OPERATION: &str = "canteen.topup";

/// What a top-up did.
#[derive(Debug, Serialize, ToSchema)]
pub struct WalletTopup {
    /// What the wallet holds now (minor units).
    pub balance: i64,
    /// The line of the ledger.
    pub entry: WalletLine,
}

struct Topup<'a> {
    student_id: &'a str,
    amount: i64,
    method: &'a str,
    reference: &'a str,
    note: &'a str,
    key: Option<String>,
}

impl Topup<'_> {
    fn content(&self) -> Value {
        json!({
            "studentId": self.student_id,
            "amount": self.amount,
            "method": self.method,
            "reference": self.reference,
            "note": self.note,
        })
    }
}

/// The line an earlier send of this request wrote. A request id sent again for something else is
/// not a retry: it is refused.
async fn earlier(
    conn: &mut PgConnection,
    workspace: &str,
    wallet: &WalletRow,
    topup: &Topup<'_>,
    key: &str,
) -> Result<Option<String>, AppError> {
    if let Some((hash, id)) = recorded(conn, workspace, OPERATION, key).await? {
        let same = hash == domain_core::idempotency::payload_hash(&topup.content());
        return if same {
            Ok(Some(id))
        } else {
            Err(reused("top-up").into())
        };
    }
    let legacy: Option<(String, String, i64, String)> = sqlx::query_as(
        "select id, kind, delta, wallet_id from canteen_ledger
          where workspace_id = $1 and client_request_id = $2",
    )
    .bind(workspace)
    .bind(key)
    .fetch_optional(conn)
    .await?;
    match legacy {
        None => Ok(None),
        Some((id, kind, delta, wallet_id))
            if kind == "topup" && delta == topup.amount && wallet_id == wallet.id =>
        {
            Ok(Some(id))
        }
        Some(_) => Err(reused("top-up").into()),
    }
}

/// A key that lost a race on the unique index is a request id used for another top-up.
fn raced(error: AppError) -> AppError {
    match error.0 {
        ApiError::Conflict {
            code: "already-exists",
            ..
        } => reused("top-up").into(),
        other => AppError(other),
    }
}

/// Put money paid at the counter into a student's wallet.
///
/// It is a line in the ledger and a change to the balance, made together under the wallet's lock,
/// so a top-up cannot be lost beside an order or counted twice. Send an `Idempotency-Key` header
/// (or `clientRequestId` in the body): a retry answers 200 with `Idempotent-Replay: true` and the
/// first top-up's line; the same id for another top-up is a 409.
#[utoipa::path(
    post,
    path = "/v1/canteen/topups",
    tag = "canteen",
    request_body(content = Value, description = "studentId, amount (minor units), method, reference?, note?, clientRequestId?"),
    params(("Idempotency-Key" = Option<String>, Header, description = "8 to 64 of A-Z a-z 0-9 . _ : -")),
    responses(
        (status = 201, body = WalletTopup),
        (status = 200, description = "A retry of a top-up that had already landed", body = WalletTopup),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such student on the register", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The wallet would pass what it can hold, or the request id was used for another top-up", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn topup(
    State(state): State<AppState>,
    access: Permitted<CanteenEdit>,
    headers: HeaderMap,
    JsonBody(body): JsonBody,
) -> Result<Response, AppError> {
    let kept = input::topup_body(&body)?;
    let asked = Topup {
        student_id: kept.text("studentId").unwrap_or_default(),
        amount: kept.whole("amount").unwrap_or_default(),
        method: kept.text("method").unwrap_or_default(),
        reference: kept.text("reference").unwrap_or_default(),
        note: kept.text("note").unwrap_or_default(),
        key: header_key(&headers)?.or_else(|| request_key(&kept)),
    };
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let workspace = access.workspace_id.as_str();
    let day = workspace_now::today(conn, workspace).await?;
    let student = find_student(conn, workspace, asked.student_id).await?;
    let wallet = lock_wallet(conn, workspace, &student.id).await?;
    if let Some(key) = asked.key.as_deref()
        && let Some(id) = earlier(conn, workspace, &wallet, &asked, key).await?
    {
        let entry = ledger_entry(conn, workspace, &id).await?;
        tx.commit().await?;
        let mut response = Json(WalletTopup {
            balance: wallet.balance,
            entry,
        })
        .into_response();
        response
            .headers_mut()
            .insert("idempotent-replay", HeaderValue::from_static("true"));
        return Ok(response);
    }
    let posted = post_movement(
        conn,
        &access,
        &wallet,
        &Movement {
            day: &day,
            kind: "topup",
            delta: asked.amount,
            method: Some(asked.method),
            reference: asked.reference,
            note: asked.note,
            client_request_id: asked.key.as_deref(),
            ..Movement::default()
        },
    )
    .await
    .map_err(raced)?;
    if let Some(key) = asked.key.as_deref() {
        remember(
            conn,
            workspace,
            OPERATION,
            key,
            &asked.content(),
            ("canteen_ledger", &posted.id),
        )
        .await
        .map_err(|e| raced(e.into()))?;
    }
    let entry = ledger_entry(conn, workspace, &posted.id).await?;
    crate::ledger::wallet_line_written(conn, &access, &posted.id).await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(WalletTopup {
            balance: posted.balance,
            entry,
        }),
    )
        .into_response())
}
