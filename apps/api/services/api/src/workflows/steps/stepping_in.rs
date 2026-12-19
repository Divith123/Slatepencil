//! Stepping in when a request is stuck: handing the step to one more person, or starting it over.
//! For those who run the institution.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use persistence::tenant::TenantTx;
use serde_json::Value;
use sqlx::types::Json as SqlJson;

use crate::workflows::{
    input,
    model::CaseEnvelope,
    policy::SettingsWorkspace,
    reading::people::{approvers_before, approvers_now, may_decide_now, team_of},
    steps::actions::{detail, event, lock, reread},
    steps::escalate,
    steps::notify::{Kind, tell},
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, record_id},
    state::AppState,
};

/// Hand the step a request is at to one more person.
#[utoipa::path(
    post,
    path = "/v1/workflows/cases/{id}/reassign",
    tag = "workflows",
    params(("id" = String, Path, description = "The request")),
    request_body(content = Value, description = "memberId: who gets the step; note?"),
    responses(
        (status = 200, body = CaseEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It was decided, or that person cannot approve it", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workflows) async fn reassign(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<CaseEnvelope>, AppError> {
    let id = record_id(&id)?;
    let body = input::reassign_body(&body)?;
    let member = body
        .get("memberId")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let note = body.get("note").and_then(Value::as_str).unwrap_or_default();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let team = team_of(conn, &access.workspace_id).await?;
    let person = team
        .iter()
        .find(|m| m.id == member)
        .ok_or_else(|| ApiError::not_found("That person was not found."))?;
    let row = lock(conn, &access, id).await?;
    if row.state != "pending" {
        return Err(ApiError::conflict("already-decided", "It was already decided.").into());
    }
    if row.requested_by_id.as_deref() == Some(&person.id) {
        return Err(ApiError::conflict(
            "asker",
            "The person who asked cannot approve their own request.",
        )
        .into());
    }
    let earlier = approvers_before(conn, &[id.to_owned()]).await?;
    let earlier = earlier.get(id).cloned().unwrap_or_default();
    if earlier.contains(&person.id) {
        return Err(ApiError::conflict(
            "approved-earlier",
            "That person approved an earlier step, so cannot approve this one.",
        )
        .into());
    }
    if may_decide_now(&person.id, &person.role, &row, &earlier) {
        return Err(ApiError::conflict(
            "already-able",
            format!(
                "{} can already approve this step.",
                domain_core::text::escape_braces(&person.name)
            ),
        )
        .into());
    }
    let key = row.step.to_string();
    let mut handed = row.handed_to.0.clone();
    handed.entry(key).or_default().push(person.id.clone());
    // A step that was left for an administrator starts waiting again.
    sqlx::query(
        "update workflow_case set handed_to = $2,
                stalled = case when stalled then false else stalled end,
                step_started_at = case when stalled then now() at time zone 'utc' else step_started_at end,
                updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(id)
    .bind(SqlJson(&handed))
    .execute(&mut *conn)
    .await?;
    let said = [format!("Handed to {}.", person.name), note.to_owned()];
    let words: Vec<&str> = said
        .iter()
        .map(String::as_str)
        .filter(|s| !s.is_empty())
        .collect();
    event(conn, &access, &row, "reassigned", &words.join(" ")).await?;
    let updated = reread(conn, id).await?;
    tell(
        conn,
        &access.workspace_id,
        Kind::Waiting,
        &updated,
        &[person.id.as_str()],
    )
    .await?;
    let case = detail(conn, &access, id).await?;
    tx.commit().await?;
    Ok(case)
}

/// Start a stalled step over: its escalations begin again.
#[utoipa::path(
    post,
    path = "/v1/workflows/cases/{id}/retry",
    tag = "workflows",
    params(("id" = String, Path, description = "The request")),
    request_body(content = Value, description = "note?"),
    responses(
        (status = 200, body = CaseEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It was decided, or it is not stalled", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workflows) async fn retry(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<CaseEnvelope>, AppError> {
    let id = record_id(&id)?;
    let body = input::note_body(&body)?;
    let note = body.get("note").and_then(Value::as_str).unwrap_or_default();
    escalate::run(&state.pool, &access.workspace_id).await?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = lock(conn, &access, id).await?;
    if row.state != "pending" {
        return Err(ApiError::conflict("already-decided", "It was already decided.").into());
    }
    if !row.stalled {
        return Err(ApiError::conflict("not-stalled", "It is not stalled.").into());
    }
    sqlx::query(
        "update workflow_case set round = round + 1, escalations = 0, stalled = false,
                step_started_at = now() at time zone 'utc', updated_at = now() at time zone 'utc' where id = $1",
    )
    .bind(id)
    .execute(&mut *conn)
    .await?;
    event(conn, &access, &row, "retried", note).await?;
    let updated = reread(conn, id).await?;
    let team = team_of(conn, &access.workspace_id).await?;
    let earlier = approvers_before(conn, &[id.to_owned()]).await?;
    let earlier = earlier.get(id).cloned().unwrap_or_default();
    let waiting = approvers_now(&team, &updated, &earlier);
    let ids: Vec<&str> = waiting.iter().map(|m| m.id.as_str()).collect();
    tell(conn, &access.workspace_id, Kind::Waiting, &updated, &ids).await?;
    let case = detail(conn, &access, id).await?;
    tx.commit().await?;
    Ok(case)
}
