//! Issuing a card, and replacing one: a new card is made and, for a replacement, the old one
//! withdrawn, as one step.

use api_contract::ApiError;
use axum::{Json, extract::State, http::StatusCode};
use domain_campus::cards::{card_label, given_to, last_day_of_card, validity_problem};
use domain_core::text::escape_braces;
use persistence::tenant::TenantTx;
use sqlx::{FromRow, PgConnection};

use crate::cards::{
    history::events::log_event,
    input,
    lifecycle::make::{Given, Look, insert_card},
    model::{CardCredential, Holder, credential, find_holder},
    policy::CardsEdit,
};
use crate::{
    error::AppError, extract::access::Permitted, http::JsonBody, shared::workspace_now,
    state::AppState,
};

#[derive(FromRow)]
struct TemplateRow {
    id: String,
    name: String,
    holder: String,
    valid_months: i32,
    footer: String,
    accent: String,
    retired: bool,
}

/// The zones every card of this kind is given, and the ones chosen, none of them retired.
async fn zones_for(
    conn: &mut PgConnection,
    workspace: &str,
    holder: &Holder,
    chosen: &[String],
) -> Result<Vec<Given>, AppError> {
    let open: Vec<(String, String)> = sqlx::query_as(
        "select id, default_for from card_zone where workspace_id = $1 and retired_at is null order by id",
    )
    .bind(workspace)
    .fetch_all(conn)
    .await?;
    if chosen
        .iter()
        .any(|id| !open.iter().any(|(zone, _)| zone == id))
    {
        return Err(ApiError::not_found("One of those zones is not available.").into());
    }
    Ok(open
        .into_iter()
        .filter(|(id, default_for)| chosen.contains(id) || given_to(default_for, &holder.kind))
        .map(|(zone_id, _)| Given {
            zone_id,
            ..Given::default()
        })
        .collect())
}

fn holds_one(name: &str) -> ApiError {
    ApiError::conflict(
        "card-in-force",
        format!(
            "{} already has a card in force. Withdraw it, or replace it, before making another.",
            escape_braces(name)
        ),
    )
}

/// Whether a database error is a run-in with a holder's card in force or a card number.
fn is_card_clash(error: &sqlx::Error) -> bool {
    error.as_database_error().is_some_and(|e| {
        e.code().as_deref() == Some("23505")
            && e.constraint()
                .is_some_and(|c| c.starts_with("card_credential_"))
    })
}

/// Make a card for a student or a member of staff, from a template.
///
/// It is good from the day given (today if none) for as many months as the template says, and
/// opens the zones given to every card of that kind and the ones chosen. A holder has one card in
/// force: a second is refused.
#[utoipa::path(
    post,
    path = "/v1/cards",
    tag = "cards",
    request_body(content = Value, description = "holderKind, holderId, templateId; validFrom?, zoneIds?"),
    responses(
        (status = 201, body = CardCredential),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such person, template or zone", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The holder has a card in force, or the template is retired or for the other kind of holder", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::cards) async fn issue(
    State(state): State<AppState>,
    access: Permitted<CardsEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<CardCredential>), AppError> {
    let kept = input::issue_body(&body)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, workspace).await?;
    let holder = find_holder(
        conn,
        workspace,
        kept.text("holderKind").unwrap_or_default(),
        kept.text("holderId").unwrap_or_default(),
    )
    .await?;
    let template: TemplateRow = sqlx::query_as(
        "select id, name, holder, valid_months, footer, accent, (retired_at is not null) as retired
           from card_template where workspace_id = $1 and id = $2",
    )
    .bind(workspace)
    .bind(kept.text("templateId").unwrap_or_default())
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ApiError::not_found("That template does not exist."))?;
    if template.retired {
        return Err(
            ApiError::conflict("template-retired", "That template is no longer used.").into(),
        );
    }
    if template.holder != holder.kind {
        return Err(ApiError::conflict(
            "template-holder",
            "That template is for the other kind of card.",
        )
        .into());
    }
    let from = kept.text("validFrom").unwrap_or(&today).to_owned();
    let months = i64::from(template.valid_months);
    if let Some(problem) = validity_problem(&from, months) {
        return Err(ApiError::invalid(problem).into());
    }
    let until = last_day_of_card(&from, months)
        .ok_or_else(|| ApiError::invalid("Choose the first day of the card."))?;
    let zones = zones_for(conn, workspace, &holder, &kept.strings("zoneIds")).await?;
    let look = Look {
        template_id: Some(&template.id),
        template_name: &template.name,
        accent: &template.accent,
        footer: &template.footer,
    };
    let made = insert_card(conn, &access, &holder, &look, (&from, &until), &zones, None).await;
    let (id, number) = match made {
        Ok(made) => made,
        Err(e) if is_card_clash(&e) => return Err(holds_one(&holder.name).into()),
        Err(e) => return Err(e.into()),
    };
    log_event(
        conn,
        &access,
        &today,
        "card.issued",
        &format!(
            "Card {} was issued to {}.",
            card_label(i64::from(number)),
            holder.name
        ),
    )
    .await?;
    let card = credential(conn, workspace, &id, &today).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(card)))
}
