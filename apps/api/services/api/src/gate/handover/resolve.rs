//! A supervisor deciding a hold. Handing the child over is only possible on the day of the hold,
//! to someone who is not barred, with the child on the register and not already out. Refusing
//! closes a hold on any day. Either way the reason is on the record.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_campus::{
    canteen::long_date,
    gate::{Claimant, HoldReason, bars_now, hold_message, same_person},
};
use domain_core::calendar::Moment;
use domain_core::names::full_name;
use persistence::tenant::TenantTx;
use sqlx::{FromRow, PgConnection};

use crate::gate::{
    clock::{STAMP, here},
    custody::grants::{GrantRow, permissions_of},
    handover::release::JUST_RELEASED,
    handover::release_model::{self, GateRelease, release_missing},
    history::log::log_event,
    input,
    policy::PickupsEdit,
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::{Access, Permitted},
    http::{JsonBody, record_id},
    state::AppState,
};
use domain_core::text::escape_braces;

#[derive(FromRow)]
struct Hold {
    id: String,
    student_id: String,
    permission_id: Option<String>,
    day: String,
    released_to: String,
    outcome: String,
}

fn decided() -> AppError {
    ApiError::conflict("hold-decided", "That hold has already been decided.").into()
}

/// Whether a hold may be turned into a handover: on the day of the hold, with the child on the
/// register and not already out, to someone who is not barred.
async fn refuse_unless_in_order(
    conn: &mut PgConnection,
    access: &Access,
    hold: &Hold,
    now: &Moment,
    registered: bool,
) -> Result<(), AppError> {
    let who = escape_braces(&hold.released_to);
    if hold.day != now.day {
        return Err(ApiError::conflict(
            "hold-old",
            format!(
                "That hold is from {}. A {{person}} can only be handed over on the day of the hold; refuse it to close it.",
                long_date(&hold.day)
            ),
        )
        .into());
    }
    if !registered {
        return Err(ApiError::conflict(
            "not-registered",
            hold_message(HoldReason::NotRegistered, &who),
        )
        .into());
    }
    let out: bool = sqlx::query_scalar(
        "select exists (select 1 from gate_release
          where student_id = $1 and day = $2::date and outcome = 'released' and returned_at is null)",
    )
    .bind(&hold.student_id)
    .bind(&now.day)
    .fetch_one(&mut *conn)
    .await?;
    if out {
        return Err(
            ApiError::conflict("already-out", hold_message(HoldReason::AlreadyOut, &who)).into(),
        );
    }
    let rows = permissions_of(
        conn,
        &access.workspace_id,
        std::slice::from_ref(&hold.student_id),
    )
    .await?
    .remove(&hold.student_id)
    .unwrap_or_default();
    let grants: Vec<_> = rows.iter().map(GrantRow::grant).collect();
    let claimant = Claimant {
        name: &hold.released_to,
        guardian_id: grants
            .iter()
            .find(|g| Some(g.id.as_str()) == hold.permission_id.as_deref())
            .and_then(|g| g.guardian_id.as_deref()),
    };
    let barred = bars_now(&grants, now).into_iter().any(|bar| {
        same_person(
            &Claimant {
                name: &bar.person_name,
                guardian_id: bar.guardian_id.as_deref(),
            },
            &claimant,
        )
    });
    if barred {
        return Err(ApiError::conflict(
            "barred",
            format!("{who} is barred from collecting them. A hold cannot override a bar: withdraw the bar first, with a reason, if it is wrong."),
        )
        .into());
    }
    Ok(())
}

/// The line the log keeps of a hold that was decided.
fn decided_line(child: &str, to: &str, released: bool, note: &str) -> String {
    if released {
        format!("{child}: the hold was lifted and they were handed to {to}. Reason: {note}")
    } else {
        format!("{child}: the hold was upheld and they were not handed to {to}. Reason: {note}")
    }
}

/// Decide a hold: hand the child over, or refuse.
#[utoipa::path(
    post,
    path = "/v1/gate/releases/{id}/resolve",
    tag = "gate",
    params(("id" = String, Path, description = "The hold")),
    request_body(content = Value, description = "resolution (released or refused), note"),
    responses(
        (status = 200, body = GateRelease),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Already decided, from another day, the child is out or has left, or the person is barred", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::gate) async fn resolve(
    State(state): State<AppState>,
    access: Permitted<PickupsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<GateRelease>, AppError> {
    record_id(&id)?;
    let kept = input::resolve_body(&body)?;
    let resolution = kept.text("resolution").unwrap_or_default();
    let note = kept.text("note").unwrap_or_default();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let now = here(conn, &access.workspace_id).await?.now;
    let hold: Hold = sqlx::query_as(
        "select id, student_id, permission_id, day::text as day, released_to, outcome
           from gate_release where workspace_id = $1 and id = $2 for update",
    )
    .bind(&access.workspace_id)
    .bind(&id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(release_missing)?;
    if hold.outcome != "held" {
        return Err(decided());
    }
    let pupil: Option<(String, String, String)> = sqlx::query_as(
        "select status, first_name, last_name from student where id = $1 for update",
    )
    .bind(&hold.student_id)
    .fetch_optional(&mut *conn)
    .await?;
    let child = pupil.as_ref().map_or_else(
        || "They".to_owned(),
        |(_, first, last)| full_name(first, Some(last)),
    );
    if resolution == "released" {
        let registered = pupil
            .as_ref()
            .is_some_and(|(status, _, _)| status == "active");
        refuse_unless_in_order(conn, &access, &hold, &now, registered).await?;
    }
    let done = sqlx::query(sqlx::AssertSqlSafe(format!(
        "update gate_release set outcome = $3, resolved_at = {STAMP}, resolved_by = $4, resolved_by_name = $5,
                resolution_note = $6, updated_at = now() at time zone 'utc'
          where id = $1 and workspace_id = $2 and outcome = 'held'"
    )))
    .bind(&hold.id)
    .bind(&access.workspace_id)
    .bind(resolution)
    .bind(&access.user.id)
    .bind(&access.user.name)
    .bind(note)
    .execute(&mut *conn)
    .await
    .map_err(|error| {
        if is_unique_violation(&error) {
            ApiError::conflict("just-released", JUST_RELEASED).into()
        } else {
            AppError::from(error)
        }
    })?;
    if done.rows_affected() == 0 {
        return Err(decided());
    }
    let summary = decided_line(&child, &hold.released_to, resolution == "released", note);
    log_event(
        conn,
        &access,
        "release.resolved",
        &summary,
        Some(&hold.student_id),
    )
    .await?;
    let decided = release_model::release(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(decided))
}
