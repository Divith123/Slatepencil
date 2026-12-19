//! Taking an award back, and putting an award in force to work on the charges it missed.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_core::{money::format_money, text::clean_text};
use domain_finance::scholarships::limits;
use persistence::tenant::TenantTx;
use serde_json::json;

use crate::scholarships::{
    awarding::application::{apply_award, reverse_award},
    awarding::outcome::{AwardOutcome, currency_of, outcome, plural, units},
    input,
    model::{AwardRow, find_scheme, lock_award},
    policy::{ScholarshipsDelete, ScholarshipsEdit},
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, record_id},
    shared::activity::{self, Entry, esc},
    state::AppState,
};

const REASON_MIN: usize = 3;

/// Take an approved award back: the charges it touched go back as they were, and the history stays.
#[utoipa::path(
    post,
    path = "/v1/scholarships/awards/{id}/revoke",
    tag = "scholarships",
    params(("id" = String, Path, description = "The award")),
    request_body(content = Value, description = "reason (at least 3 characters)"),
    responses(
        (status = 200, body = AwardOutcome),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The award is not in force", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::scholarships) async fn revoke(
    State(state): State<AppState>,
    access: Permitted<ScholarshipsDelete>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<AwardOutcome>, AppError> {
    record_id(&id)?;
    let kept = input::revoke_body(&body)?;
    let reason = clean_text(kept.text("reason").unwrap_or_default(), limits::NOTE);
    if units(&reason) < REASON_MIN {
        return Err(ApiError::invalid("Say why the award is taken back.").into());
    }
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let currency = currency_of(conn, &access.workspace_id).await?;
    let award = lock_award(conn, &access.workspace_id, &id).await?;
    if award.status != "approved" {
        return Err(ApiError::conflict(
            "not-in-force",
            "Only an award in force can be taken back.",
        )
        .into());
    }
    let scheme = find_scheme(conn, &access.workspace_id, &award.scheme_id, false).await?;
    let total: i64 = sqlx::query_scalar(
        "select coalesce(sum(amount), 0)::bigint from scholarship_adjustment where award_id = $1 and reversed_at is null",
    )
    .bind(&id)
    .fetch_one(&mut *conn)
    .await?;
    let reversed = reverse_award(conn, &id, "The award was taken back.").await?;
    sqlx::query(
        "update scholarship_award set status = 'revoked', revoked_by_id = $2, revoked_by_name = $3,
                revoked_at = now() at time zone 'utc', revoke_reason = $4, updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(&id)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .bind(&reason)
    .execute(&mut *conn)
    .await?;
    let putting = if reversed > 0 {
        format!(
            ", putting {} back on {reversed} charge{}",
            format_money(total, &currency),
            plural(reversed)
        )
    } else {
        String::new()
    };
    activity::log(
        conn,
        &access,
        &Entry {
            target_type: "student",
            target_id: &award.student_id,
            kind: "fee.scholarship.revoked",
            summary: format!(
                "took back the scholarship {}{}: {}",
                esc(&scheme.name),
                esc(&putting),
                esc(&reason)
            ),
            details: json!({"awardId": id, "schemeId": scheme.id, "amount": total}),
        },
    )
    .await?;
    let answer = outcome(conn, &access, &id, None).await?;
    crate::ledger::awards_changed(conn, &access, std::slice::from_ref(&id)).await?;
    tx.commit().await?;
    Ok(answer)
}

/// Apply an award in force to the charges no scholarship covers yet: ones raised before it was
/// approved that it could not touch then, or ones whose own concession has since been taken off.
#[utoipa::path(
    post,
    path = "/v1/scholarships/awards/{id}/sync",
    tag = "scholarships",
    params(("id" = String, Path, description = "The award")),
    responses(
        (status = 200, body = AwardOutcome),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The award is not in force", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::scholarships) async fn sync(
    State(state): State<AppState>,
    access: Permitted<ScholarshipsEdit>,
    Path(id): Path<String>,
) -> Result<Json<AwardOutcome>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let award: AwardRow = lock_award(conn, &access.workspace_id, &id).await?;
    if award.status != "approved" {
        return Err(ApiError::conflict(
            "not-in-force",
            "Only an award in force takes money off charges.",
        )
        .into());
    }
    let scheme = find_scheme(conn, &access.workspace_id, &award.scheme_id, true).await?;
    let application = apply_award(conn, &award, &scheme, None).await?;
    let answer = outcome(conn, &access, &id, Some(&application)).await?;
    crate::ledger::awards_changed(conn, &access, std::slice::from_ref(&id)).await?;
    tx.commit().await?;
    Ok(answer)
}
