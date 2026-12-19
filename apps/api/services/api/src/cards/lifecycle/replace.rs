//! Replacing a card: the old one withdrawn and its holder given a new one, as one step.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_campus::cards::{card_label, last_day_of_card};
use persistence::tenant::TenantTx;
use sqlx::{FromRow, PgConnection};

use crate::cards::{
    history::events::log_event,
    input,
    lifecycle::make::{Given, Look, insert_card},
    lifecycle::withdraw::withdrawal_problem,
    model::{CardCredential, credential, find_holder, no_card},
    policy::CardsEdit,
};
use crate::{
    canteen::request::form::Kept,
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, record_id},
    shared::workspace_now,
    state::AppState,
};

#[derive(FromRow)]
struct OldCard {
    id: String,
    number: i32,
    status: String,
    holder_kind: String,
    student_id: Option<String>,
    staff_id: Option<String>,
    template_id: Option<String>,
    template_name: String,
    accent: String,
    footer: String,
    valid_until: String,
}

#[derive(FromRow)]
struct AccessRow {
    zone_id: String,
    valid_from: Option<String>,
    valid_until: Option<String>,
    weekdays: Option<i32>,
    from_time: Option<String>,
    until_time: Option<String>,
}

/// Withdraws the card `old` in force, for `reason`; the one conditional update that decides who won
/// when two people replace one card at once.
async fn withdraw_old(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
    kept: &Kept,
) -> Result<(), AppError> {
    let done = sqlx::query(
        "update card_credential set status = 'revoked', revoked_at = now() at time zone 'utc',
                revoked_reason = $2, revoked_note = $3, revoked_by = $4, revoked_by_name = $5,
                updated_at = now() at time zone 'utc'
          where id = $1 and status = 'active'",
    )
    .bind(id)
    .bind(kept.text("reason"))
    .bind(kept.text("note").unwrap_or_default())
    .bind(&access.user.id)
    .bind(&access.user.name)
    .execute(conn)
    .await?;
    if done.rows_affected() == 1 {
        Ok(())
    } else {
        Err(ApiError::conflict("already-withdrawn", "That card was withdrawn already.").into())
    }
}

/// How long a replacement is good for: a fresh term from today by the card's template, else the old
/// card's last day if it still has days left, else a year.
async fn replacement_until(
    conn: &mut PgConnection,
    old: &OldCard,
    today: &str,
) -> Result<String, AppError> {
    let months: Option<i32> = match &old.template_id {
        Some(id) => {
            sqlx::query_scalar(
                "select valid_months from card_template where id = $1 and retired_at is null",
            )
            .bind(id)
            .fetch_optional(conn)
            .await?
        }
        None => None,
    };
    let from_today = |months: i64| {
        last_day_of_card(today, months)
            .ok_or_else(|| AppError(ApiError::invalid("Choose the first day of the card.")))
    };
    match months {
        Some(months) => from_today(i64::from(months)),
        None if old.valid_until.as_str() >= today => Ok(old.valid_until.clone()),
        None => from_today(12),
    }
}

/// The card, held for this request, and still in force.
async fn load_old(conn: &mut PgConnection, workspace: &str, id: &str) -> Result<OldCard, AppError> {
    sqlx::query("select 1 from card_credential where workspace_id = $1 and id = $2 for update")
        .bind(workspace)
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(no_card)?;
    let old: OldCard = sqlx::query_as(
        "select id, number, status, holder_kind, student_id, staff_id, template_id, template_name, accent,
                footer, valid_until::text as valid_until
           from card_credential where id = $1",
    )
    .bind(id)
    .fetch_one(conn)
    .await?;
    if old.status != "active" {
        return Err(
            ApiError::conflict("already-withdrawn", "That card was withdrawn already.").into(),
        );
    }
    Ok(old)
}

/// What the old card opens, to give the new one the same.
async fn copied_zones(conn: &mut PgConnection, old: &str) -> Result<Vec<Given>, sqlx::Error> {
    let rows: Vec<AccessRow> = sqlx::query_as(
        "select zone_id, valid_from::text as valid_from, valid_until::text as valid_until, weekdays,
                to_char(from_time, 'HH24:MI:SS') as from_time, to_char(until_time, 'HH24:MI:SS') as until_time
           from card_access where credential_id = $1 order by zone_id",
    )
    .bind(old)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|one| Given {
            zone_id: one.zone_id,
            valid_from: one.valid_from,
            valid_until: one.valid_until,
            weekdays: one.weekdays,
            from_time: one.from_time,
            until_time: one.until_time,
        })
        .collect())
}

/// Withdraw a card and make its holder a new one, as one step, so there is never a moment with two
/// cards in force or with none.
///
/// The new card opens what the old one did, over the same hours, and is good for a fresh term from
/// today. Two people replacing the same card at once make one new card: the second finds it
/// already withdrawn.
#[utoipa::path(
    post,
    path = "/v1/cards/{id}/replace",
    tag = "cards",
    params(("id" = String, Path, description = "The card")),
    request_body(content = Value, description = "reason; note? (at least 3 characters when the reason is other)"),
    responses(
        (status = 201, body = CardCredential),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The card was withdrawn already, or its holder is gone", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::cards) async fn replace(
    State(state): State<AppState>,
    access: Permitted<CardsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<CardCredential>), AppError> {
    record_id(&id)?;
    let kept = input::withdraw_body(&body)?;
    if let Some(problem) = withdrawal_problem(&kept) {
        return Err(problem.into());
    }
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, workspace).await?;
    let old = load_old(conn, workspace, &id).await?;
    let Some(holder_id) = old.student_id.as_deref().or(old.staff_id.as_deref()) else {
        return Err(ApiError::conflict(
            "holder-gone",
            "The holder of that card is no longer on the register.",
        )
        .into());
    };
    let holder = find_holder(conn, workspace, &old.holder_kind, holder_id).await?;
    let until = replacement_until(conn, &old, &today).await?;
    let zones = copied_zones(conn, &old.id).await?;
    withdraw_old(conn, &access, &old.id, &kept).await?;
    let look = Look {
        template_id: old.template_id.as_deref(),
        template_name: &old.template_name,
        accent: &old.accent,
        footer: &old.footer,
    };
    let made = insert_card(
        conn,
        &access,
        &holder,
        &look,
        (&today, &until),
        &zones,
        Some(&old.id),
    )
    .await;
    let (made_id, made_number) = match made {
        Ok(made) => made,
        Err(e) if crate::error::is_unique_violation(&e) => {
            return Err(
                ApiError::conflict("already-replaced", "That card was replaced already.").into(),
            );
        }
        Err(e) => return Err(e.into()),
    };
    let reason = kept.text("reason").unwrap_or_default();
    log_event(
        conn,
        &access,
        &today,
        "card.replaced",
        &format!(
            "Card {} of {} was replaced by {}. Reason: {reason}.",
            card_label(i64::from(old.number)),
            holder.name,
            card_label(i64::from(made_number))
        ),
    )
    .await?;
    let card = credential(conn, workspace, &made_id, &today).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(card)))
}
