//! Handing a child over at the gate. The decision to release is made by the domain rule, never
//! here, so what the screen shows and what the server allows cannot drift apart. Anything that is
//! not clearly in order becomes a hold for a supervisor, and a supervisor cannot hand a child to
//! someone who is barred: the bar has to be lifted first, with a reason on the record.

use api_contract::ApiError;
use axum::{Json, extract::State};
use domain_campus::gate::{HoldReason, ReleaseAsk, ReleaseDecision, decide_release, hold_message};
use domain_core::names::full_name;
use persistence::tenant::TenantTx;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::gate::{
    clock::{STAMP, here},
    custody::grants::{GrantRow, permissions_of},
    handover::release_model::GateReleaseResult,
    history::log::log_event,
    input,
    policy::GateEdit,
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::{Access, Permitted},
    http::JsonBody,
    state::AppState,
};

pub(in crate::gate) const JUST_RELEASED: &str = "They have just been handed over by someone else.";
const NEXT_STEP: &str = "A supervisor has been asked to decide. Do not hand them over.";
const NOT_ON_REGISTER: &str = "That person is not on the register.";

/// Who is at the gate, and the child, as a handover is asked for.
struct Handover<'a> {
    access: &'a Access,
    student_id: &'a str,
    day: &'a str,
    id_checked: bool,
    id_note: &'a str,
}

fn non_empty(text: &str) -> Option<&str> {
    (!text.is_empty()).then_some(text)
}

/// What a release row is written with.
struct Row<'a> {
    id: &'a str,
    permission: Option<&'a str>,
    outcome: &'a str,
    reason: Option<&'a str>,
    released_to: &'a str,
    relation: &'a str,
    /// Decided by the rule at the moment it is written (a barred person turned away).
    resolution: Option<&'a str>,
}

async fn insert(
    conn: &mut PgConnection,
    h: &Handover<'_>,
    row: &Row<'_>,
) -> Result<(), sqlx::Error> {
    let (resolved_at, resolved_by) = if row.resolution.is_some() {
        (STAMP, "Turned away by rule")
    } else {
        ("null", "")
    };
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into gate_release (id, workspace_id, student_id, permission_id, day, released_to, relation,
                outcome, reason, id_checked, id_note, at, resolved_at, resolved_by_name, resolution_note,
                actor_id, actor_name)
         values ($1, $2, $3, $4, $5::date, $6, $7, $8, $9, $10, $11, {STAMP}, {resolved_at}, $12, $13, $14, $15)"
    )))
    .bind(row.id)
    .bind(&h.access.workspace_id)
    .bind(h.student_id)
    .bind(row.permission)
    .bind(h.day)
    .bind(row.released_to)
    .bind(row.relation)
    .bind(row.outcome)
    .bind(row.reason)
    .bind(h.id_checked)
    .bind(h.id_note)
    .bind(resolved_by)
    .bind(row.resolution.unwrap_or_default())
    .bind(&h.access.user.id)
    .bind(&h.access.user.name)
    .execute(conn)
    .await?;
    Ok(())
}

#[derive(sqlx::FromRow)]
struct TodayRelease {
    id: String,
    outcome: String,
    back: bool,
}

/// What is known about the child before the officer's ask is decided.
struct Facts {
    child: String,
    registered: bool,
    rows: Vec<GrantRow>,
    today: Vec<TodayRelease>,
}

/// Takes hold of the child's row, which makes two officers handing over the same child at the same
/// moment take turns (the second sees the first's handover and is held), then reads the child's
/// permissions and what happened at the gate for them today.
async fn facts(
    conn: &mut PgConnection,
    access: &Access,
    student: &str,
    day: &str,
) -> Result<Facts, AppError> {
    let pupil: Option<(String, String, String)> = sqlx::query_as(
        "select status, first_name, last_name from student where workspace_id = $1 and id = $2 for update",
    )
    .bind(&access.workspace_id)
    .bind(student)
    .fetch_optional(&mut *conn)
    .await?;
    let (status, first, last) = pupil.ok_or_else(|| ApiError::not_found(NOT_ON_REGISTER))?;
    let rows = permissions_of(conn, &access.workspace_id, &[student.to_owned()])
        .await?
        .remove(student)
        .unwrap_or_default();
    let today: Vec<TodayRelease> = sqlx::query_as(
        "select id, outcome, returned_at is not null as back from gate_release
          where workspace_id = $1 and student_id = $2 and day = $3::date order by seq",
    )
    .bind(&access.workspace_id)
    .bind(student)
    .bind(day)
    .fetch_all(conn)
    .await?;
    Ok(Facts {
        child: full_name(&first, Some(&last)),
        registered: status == "active",
        rows,
        today,
    })
}

/// Hands a child over, or holds the release for a supervisor. Always records what happened.
#[utoipa::path(
    post,
    path = "/v1/gate/pickup/release",
    tag = "gate",
    request_body(content = Value, description = "studentId, idChecked; grantId? or name?, relation?, idNote?"),
    responses(
        (status = 200, body = GateReleaseResult),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "They have just been handed over by someone else", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::gate) async fn release(
    State(state): State<AppState>,
    access: Permitted<GateEdit>,
    JsonBody(body): JsonBody,
) -> Result<Json<GateReleaseResult>, AppError> {
    let kept = input::release_body(&body)?;
    let grant_id = kept.text("grantId");
    let name = kept.text("name").unwrap_or_default();
    if grant_id.is_none() && name.is_empty() {
        return Err(ApiError::invalid("Say who is collecting, or pick them from the list.").into());
    }
    let student_id = kept.text("studentId").unwrap_or_default();
    let id_checked = kept.flag("idChecked") == Some(true);
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let now = here(conn, &access.workspace_id).await?.now;
    let facts = facts(conn, &access, student_id, &now.day).await?;
    let grants: Vec<_> = facts.rows.iter().map(GrantRow::grant).collect();
    let open_hold = facts.today.iter().find(|r| r.outcome == "held");
    let decision = decide_release(&ReleaseAsk {
        grants: &grants,
        grant_id,
        name,
        id_checked,
        registered: facts.registered,
        already_out: facts
            .today
            .iter()
            .any(|r| r.outcome == "released" && !r.back),
        hold_open: open_hold.is_some(),
        now: &now,
    });
    let picked = grant_id.and_then(|id| facts.rows.iter().find(|r| r.id == id));
    let h = Handover {
        access: &access,
        student_id,
        day: &now.day,
        id_checked,
        id_note: kept.text("idNote").unwrap_or_default(),
    };
    let typed = kept.text("relation").unwrap_or_default();
    let base_relation = picked
        .and_then(|p| non_empty(&p.relation))
        .or(non_empty(typed))
        .unwrap_or_default();
    let id = Uuid::new_v4().to_string();
    let result = match decision {
        ReleaseDecision::Release { grant_id, who } => {
            let relation = facts
                .rows
                .iter()
                .find(|r| r.id == grant_id)
                .and_then(|r| non_empty(&r.relation))
                .unwrap_or(base_relation);
            let row = Row {
                id: &id,
                permission: Some(&grant_id),
                outcome: "released",
                reason: None,
                released_to: &who,
                relation,
                resolution: None,
            };
            handed_over(conn, &h, &row, &facts.child).await?
        }
        ReleaseDecision::Hold { reason, who } => {
            let held = Held {
                id,
                reason,
                message: hold_message(reason, &who),
                who: &who,
                picked: picked.map(|p| p.id.as_str()),
                relation: base_relation,
                child: &facts.child,
                open: open_hold.map(|r| r.id.as_str()),
            };
            held_back(conn, &h, &held).await?
        }
    };
    tx.commit().await?;
    Ok(Json(result))
}

/// Records a child handed over.
async fn handed_over(
    conn: &mut PgConnection,
    h: &Handover<'_>,
    row: &Row<'_>,
    child: &str,
) -> Result<GateReleaseResult, AppError> {
    insert(conn, h, row).await.map_err(release_clash)?;
    let how = if row.relation.is_empty() {
        String::new()
    } else {
        format!(" ({})", row.relation)
    };
    let who = row.released_to;
    let summary = format!("{child} was handed to {who}{how}, identity checked.");
    log_event(
        conn,
        h.access,
        "release.released",
        &summary,
        Some(h.student_id),
    )
    .await?;
    Ok(GateReleaseResult {
        release_id: row.id.to_owned(),
        outcome: "released",
        message: format!("Handed over to {who}."),
        reason: None,
    })
}

fn release_clash(error: sqlx::Error) -> AppError {
    if is_unique_violation(&error) {
        ApiError::conflict("just-released", JUST_RELEASED).into()
    } else {
        error.into()
    }
}

/// A release that was not made, and why.
struct Held<'a> {
    id: String,
    reason: HoldReason,
    who: &'a str,
    message: String,
    picked: Option<&'a str>,
    relation: &'a str,
    child: &'a str,
    /// The hold already waiting for a supervisor, if one is.
    open: Option<&'a str>,
}

/// Records a release that was held, or a barred person turned away.
async fn held_back(
    conn: &mut PgConnection,
    h: &Handover<'_>,
    f: &Held<'_>,
) -> Result<GateReleaseResult, AppError> {
    let Held {
        id,
        reason,
        who,
        message,
        picked,
        relation,
        child,
        open,
    } = f;
    // A barred person is turned away by rule, and always has a record of their own. It is never
    // folded into a hold that happens to be waiting: that would hide it from the people who most
    // need to know.
    if *reason == HoldReason::Barred {
        let row = Row {
            id,
            permission: *picked,
            outcome: "refused",
            reason: Some(reason.as_str()),
            released_to: who,
            relation,
            resolution: Some(message),
        };
        insert(conn, h, &row).await.map_err(release_clash)?;
        let summary = format!("{child}: {who} was turned away. {message}");
        log_event(
            conn,
            h.access,
            "release.refused",
            &summary,
            Some(h.student_id),
        )
        .await?;
        return Ok(GateReleaseResult {
            release_id: id.clone(),
            outcome: "refused",
            message: format!("{message} Do not hand them over. A supervisor can see this attempt."),
            reason: Some(reason.as_str()),
        });
    }
    // Another hold is already waiting: the attempt is logged, and not added a second time.
    if let Some(waiting) = open {
        let summary =
            format!("{child}: another attempt, by {who}, while a hold was waiting. {message}");
        log_event(conn, h.access, "release.held", &summary, Some(h.student_id)).await?;
        return Ok(GateReleaseResult {
            release_id: (*waiting).to_owned(),
            outcome: "held",
            message: format!("{message} {NEXT_STEP}"),
            reason: Some(reason.as_str()),
        });
    }
    let row = Row {
        id,
        permission: *picked,
        outcome: "held",
        reason: Some(reason.as_str()),
        released_to: who,
        relation,
        resolution: None,
    };
    insert(conn, h, &row).await.map_err(release_clash)?;
    let summary = format!("{child}: release to {who} held. {message}");
    log_event(conn, h.access, "release.held", &summary, Some(h.student_id)).await?;
    Ok(GateReleaseResult {
        release_id: id.clone(),
        outcome: "held",
        message: format!("{message} {NEXT_STEP}"),
        reason: Some(reason.as_str()),
    })
}
