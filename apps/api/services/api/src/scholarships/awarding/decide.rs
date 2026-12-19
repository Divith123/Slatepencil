//! Deciding an application that waits. Whoever raised it cannot decide it. Approving takes the award's
//! share off the student's open charges in the same step, within the scheme's seats and budget; if the
//! budget cannot carry it, nothing is approved. The decision commits with its timeline entry or not at all.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_core::{money::format_money, text::clean_text};
use domain_finance::scholarships::{limits, may_decide_award};
use persistence::tenant::TenantTx;
use serde_json::json;
use sqlx::PgConnection;

use crate::scholarships::{
    awarding::application::{Application, apply_award},
    awarding::outcome::{AwardOutcome, currency_of, outcome, plural, units},
    input,
    model::{AwardRow, SchemeRow, find_scheme, lock_award},
    policy::ScholarshipsDelete,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, record_id},
    shared::activity::{self, Entry, esc},
    state::AppState,
};

const REASON_MIN: usize = 3;

/// The sentence that says an application was already answered.
fn decided() -> AppError {
    ApiError::conflict(
        "already-decided",
        "This application has already been decided.",
    )
    .into()
}

/// An application can be decided while it waits, and not by whoever raised it.
fn check_decidable(award: &AwardRow, access: &Access) -> Result<(), AppError> {
    if award.status != "pending" {
        return Err(decided());
    }
    if !may_decide_award(award.raised_by_id.as_deref(), &access.member_id) {
        return Err(ApiError::conflict(
            "decider-is-maker",
            "Someone other than the person who raised it has to decide.",
        )
        .into());
    }
    Ok(())
}

/// A scheme with seats takes no more approvals than it has.
async fn check_seats(conn: &mut PgConnection, scheme: &SchemeRow) -> Result<(), AppError> {
    let Some(seats) = scheme.seats else {
        return Ok(());
    };
    let held: i64 = sqlx::query_scalar(
        "select count(*) from scholarship_award where scheme_id = $1 and status = 'approved'",
    )
    .bind(&scheme.id)
    .fetch_one(conn)
    .await?;
    if held >= i64::from(seats) {
        return Err(ApiError::conflict(
            "seats-full",
            format!("All {seats} awards of this scholarship are in force. Take one back first."),
        )
        .into());
    }
    Ok(())
}

/// Applies a freshly approved award, refusing when the budget cannot carry it.
async fn approve(
    conn: &mut PgConnection,
    award: &AwardRow,
    scheme: &SchemeRow,
    currency: &str,
) -> Result<Application, AppError> {
    let application = apply_award(conn, award, scheme, None).await?;
    if let Some(room) = application.room
        && application.wanted > room
    {
        return Err(ApiError::conflict(
            "budget-short",
            format!(
                "The budget of {} has {} left, and this award would take {}.",
                esc(&scheme.name),
                format_money(room, currency),
                format_money(application.wanted, currency)
            ),
        )
        .into());
    }
    Ok(application)
}

/// What the timeline says of a decision.
fn decision_summary(
    scheme_name: &str,
    note: &str,
    approved: Option<(&Application, &str)>,
) -> String {
    let Some((application, currency)) = approved else {
        return format!(
            "declined the scholarship {}: {}",
            esc(scheme_name),
            esc(note)
        );
    };
    let total: i64 = application.planned.iter().map(|one| one.amount).sum();
    let taking = if total > 0 {
        let n = i64::try_from(application.planned.len()).unwrap_or(i64::MAX);
        format!(
            ", taking {} off {n} charge{}",
            format_money(total, currency),
            plural(n)
        )
    } else {
        String::new()
    };
    let because = if note.is_empty() {
        String::new()
    } else {
        format!(": {note}")
    };
    format!(
        "approved the scholarship {}{}{}",
        esc(scheme_name),
        esc(&taking),
        esc(&because)
    )
}

/// Approve or decline an application that is waiting. Whoever raised it cannot decide it. Approving
/// takes the award's share off the student's open charges in the same step; if the budget cannot
/// carry it, nothing is approved.
#[utoipa::path(
    post,
    path = "/v1/scholarships/awards/{id}/decision",
    tag = "scholarships",
    params(("id" = String, Path, description = "The application")),
    request_body(content = Value, description = "decision (approve|reject), note (at least 3 characters when declining)"),
    responses(
        (status = 200, body = AwardOutcome),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Already decided, decided by whoever raised it, no seat left or the budget cannot carry it", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::scholarships) async fn decide(
    State(state): State<AppState>,
    access: Permitted<ScholarshipsDelete>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<AwardOutcome>, AppError> {
    record_id(&id)?;
    let kept = input::decision_body(&body)?;
    let wants_approval = kept.text("decision") == Some("approve");
    let note = clean_text(kept.text("note").unwrap_or_default(), limits::NOTE);
    if !wants_approval && units(&note) < REASON_MIN {
        return Err(ApiError::invalid("Say why it is declined.").into());
    }
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let currency = currency_of(conn, &access.workspace_id).await?;

    let award = lock_award(conn, &access.workspace_id, &id).await?;
    check_decidable(&award, &access)?;
    let scheme = find_scheme(conn, &access.workspace_id, &award.scheme_id, true).await?;
    if wants_approval {
        check_seats(conn, &scheme).await?;
    }
    let changed = sqlx::query(
        "update scholarship_award set status = $2, decided_by_id = $3, decided_by_name = $4,
                decided_at = now() at time zone 'utc', decision_note = $5, updated_at = now() at time zone 'utc'
          where id = $1 and status = 'pending'",
    )
    .bind(&id)
    .bind(if wants_approval { "approved" } else { "rejected" })
    .bind(&access.member_id)
    .bind(&access.user.name)
    .bind(&note)
    .execute(&mut *conn)
    .await?;
    if changed.rows_affected() == 0 {
        return Err(decided());
    }
    let application = if wants_approval {
        Some(approve(conn, &award, &scheme, &currency).await?)
    } else {
        None
    };
    let total: i64 = application
        .as_ref()
        .map_or(0, |a| a.planned.iter().map(|one| one.amount).sum());
    activity::log(
        conn,
        &access,
        &Entry {
            target_type: "student",
            target_id: &award.student_id,
            kind: if wants_approval {
                "fee.scholarship.approved"
            } else {
                "fee.scholarship.rejected"
            },
            summary: decision_summary(
                &scheme.name,
                &note,
                application.as_ref().map(|a| (a, currency.as_str())),
            ),
            details: json!({"awardId": id, "schemeId": scheme.id, "amount": total}),
        },
    )
    .await?;
    let answer = outcome(conn, &access, &id, application.as_ref()).await?;
    if wants_approval {
        crate::ledger::awards_changed(conn, &access, std::slice::from_ref(&id)).await?;
    }
    tx.commit().await?;
    Ok(answer)
}
