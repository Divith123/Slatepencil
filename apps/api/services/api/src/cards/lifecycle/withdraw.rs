//! Withdrawing a card, and printing the cards in force.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_campus::cards::{card_label, code_of};
use domain_core::text::is_js_space;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::cards::{
    history::events::log_event,
    input,
    model::{CardCredential, credential, no_card},
    policy::CardsEdit,
};
use crate::{
    canteen::request::form::Kept,
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, record_id},
    shared::workspace_now,
    state::AppState,
};

/// Why a card cannot be withdrawn on this note: "other" says nothing on its own.
pub(in crate::cards) fn withdrawal_problem(kept: &Kept) -> Option<ApiError> {
    let note = kept.text("note").unwrap_or_default();
    (kept.text("reason") == Some("other")
        && note.trim_matches(is_js_space).encode_utf16().count() < 3)
        .then(|| ApiError::invalid("Say why, so the record shows the reason."))
}

/// Withdraw a card: it opens nothing from now on.
///
/// It is one conditional update, so two people withdrawing the same card at once withdraw it once,
/// and the answer the second gets is that it is done already. From the moment this commits, every
/// scan of the card is turned away: a scan that is deciding holds the card's row, and a withdrawal
/// waits for it.
#[utoipa::path(
    post,
    path = "/v1/cards/{id}/withdraw",
    tag = "cards",
    params(("id" = String, Path, description = "The card")),
    request_body(content = Value, description = "reason; note? (at least 3 characters when the reason is other)"),
    responses(
        (status = 200, body = CardCredential),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The card was withdrawn already", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::cards) async fn withdraw(
    State(state): State<AppState>,
    access: Permitted<CardsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<CardCredential>, AppError> {
    record_id(&id)?;
    let kept = input::withdraw_body(&body)?;
    if let Some(problem) = withdrawal_problem(&kept) {
        return Err(problem.into());
    }
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, workspace).await?;
    let reason = kept.text("reason").unwrap_or_default();
    let done: Option<(i32, String)> = sqlx::query_as(
        "update card_credential set status = 'revoked', revoked_at = now() at time zone 'utc',
                revoked_reason = $3, revoked_note = $4, revoked_by = $5, revoked_by_name = $6,
                updated_at = now() at time zone 'utc'
          where workspace_id = $1 and id = $2 and status = 'active'
          returning number, holder_name",
    )
    .bind(workspace)
    .bind(&id)
    .bind(reason)
    .bind(kept.text("note").unwrap_or_default())
    .bind(&access.user.id)
    .bind(&access.user.name)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((number, holder_name)) = done else {
        let seen: bool = sqlx::query_scalar(
            "select exists (select 1 from card_credential where workspace_id = $1 and id = $2)",
        )
        .bind(workspace)
        .bind(&id)
        .fetch_one(&mut *conn)
        .await?;
        return Err(if seen {
            ApiError::conflict("already-withdrawn", "That card was withdrawn already.").into()
        } else {
            no_card()
        });
    };
    log_event(
        conn,
        &access,
        &today,
        "card.revoked",
        &format!(
            "Card {} of {holder_name} was withdrawn. Reason: {reason}.",
            card_label(i64::from(number))
        ),
    )
    .await?;
    let card = credential(conn, workspace, &id, &today).await?;
    tx.commit().await?;
    Ok(Json(card))
}

/// What a card face is printed from. The code is the card's own signed QR.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CardPrint {
    /// The card.
    pub id: String,
    /// The number as printed.
    pub label: String,
    /// `student` or `staff`.
    pub holder_kind: String,
    /// Whose it is.
    pub holder_name: String,
    /// Their admission number or employee ID.
    pub holder_number: String,
    /// Their class or designation.
    pub holder_group: String,
    /// Its colour.
    pub accent: String,
    /// The line at the foot of the card.
    pub footer: String,
    /// The last day it is good.
    pub valid_until: String,
    /// The institution's name.
    pub institution: String,
    /// What the QR code holds.
    pub payload: String,
}

/// The cards to print.
#[derive(Debug, Serialize, ToSchema)]
pub struct CardPrintList {
    /// By card number.
    pub cards: Vec<CardPrint>,
}

#[derive(FromRow)]
struct PrintRow {
    id: String,
    number: i32,
    status: String,
    holder_kind: String,
    holder_name: String,
    holder_number: String,
    holder_group: String,
    accent: String,
    footer: String,
    valid_until: String,
}

/// The signed codes of cards in force, to print them. Only a card in force can be printed, and
/// only by someone who may issue cards, since a printed code opens doors; every print is logged.
#[utoipa::path(
    post,
    path = "/v1/cards/print",
    tag = "cards",
    request_body(content = Value, description = "ids: up to 24 cards"),
    responses(
        (status = 200, body = CardPrintList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "A card was withdrawn", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::cards) async fn print(
    State(state): State<AppState>,
    access: Permitted<CardsEdit>,
    JsonBody(body): JsonBody,
) -> Result<Json<CardPrintList>, AppError> {
    let ids = input::print_body(&body)?.strings("ids");
    if ids.is_empty() {
        return Err(ApiError::invalid("Choose the cards to print.").into());
    }
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, workspace).await?;
    let rows: Vec<PrintRow> = sqlx::query_as(
        "select id, number, status, holder_kind, holder_name, holder_number, holder_group, accent, footer,
                valid_until::text as valid_until
           from card_credential where workspace_id = $1 and id = any($2) order by number",
    )
    .bind(workspace)
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?;
    let distinct: std::collections::HashSet<&String> = ids.iter().collect();
    if rows.len() != distinct.len() {
        return Err(no_card());
    }
    if rows.iter().any(|row| row.status != "active") {
        return Err(
            ApiError::conflict("card-withdrawn", "A withdrawn card cannot be printed.").into(),
        );
    }
    let institution: String = sqlx::query_scalar("select name from workspace where id = $1")
        .bind(workspace)
        .fetch_optional(&mut *conn)
        .await?
        .unwrap_or_default();
    let labels: Vec<String> = rows
        .iter()
        .map(|r| card_label(i64::from(r.number)))
        .collect();
    log_event(
        conn,
        &access,
        &today,
        "card.printed",
        &format!("Printed {}.", labels.join(", ")),
    )
    .await?;
    tx.commit().await?;
    let cards = rows
        .into_iter()
        .zip(labels)
        .map(|(row, label)| CardPrint {
            payload: code_of(&state.auth_secret, workspace, &row.id),
            id: row.id,
            label,
            holder_kind: row.holder_kind,
            holder_name: row.holder_name,
            holder_number: row.holder_number,
            holder_group: row.holder_group,
            accent: row.accent,
            footer: row.footer,
            valid_until: row.valid_until,
            institution: institution.clone(),
        })
        .collect();
    Ok(Json(CardPrintList { cards }))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::cards::input::withdraw_body;

    fn problem(body: &serde_json::Value) -> Option<String> {
        withdrawal_problem(&withdraw_body(body).unwrap()).map(|e| e.to_string())
    }

    #[test]
    fn another_reason_wants_a_note_of_at_least_three_characters() {
        let wanted = Some("Say why, so the record shows the reason.".to_owned());
        assert_eq!(problem(&json!({"reason": "other"})), wanted);
        assert_eq!(problem(&json!({"reason": "other", "note": " ab "})), wanted);
        assert_eq!(problem(&json!({"reason": "other", "note": "abc"})), None);
        assert_eq!(problem(&json!({"reason": "lost"})), None);
    }
}
