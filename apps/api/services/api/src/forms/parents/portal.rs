//! The forms a parent is asked to answer, one per child. A parent only ever reaches forms sent to a
//! child they are a guardian of, and never anyone else's answers.

use axum::{
    Json,
    extract::{Path, State},
};
use domain_core::names::compare_names;
use persistence::tenant::TenantTx;

use crate::forms::{
    answers::retention::{purge_form, purge_workspace},
    model::effective_status,
    parents::portal_answer::{judge_answers, store_response},
    parents::portal_model::{
        Found, PortalFormEnvelope, PortalFormItem, PortalFormList, children_of, present, read,
        select, summary,
    },
    request::input,
};
use crate::{
    error::AppError,
    extract::kinds::Parent,
    http::{JsonBody, record_id},
    shared::workspace_now,
    state::AppState,
};
use api_contract::ApiError;
use domain_operations::forms::{FormKind, asks_consent};

/// The forms sent for this parent's children: what waits first, then what was answered.
#[utoipa::path(
    get,
    path = "/v1/portal/forms",
    tag = "portal",
    responses(
        (status = 200, body = PortalFormList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::forms) async fn list(
    State(state): State<AppState>,
    parent: Parent,
) -> Result<Json<PortalFormList>, AppError> {
    if parent.children.is_empty() {
        return Ok(Json(PortalFormList { forms: Vec::new() }));
    }
    let mut tx = TenantTx::begin(&state.pool, &parent.workspace_id).await?;
    let conn = tx.conn();
    purge_workspace(conn, &parent.workspace_id).await?;
    let today = workspace_now::today(conn, &parent.workspace_id).await?;
    let found: Vec<Found> = sqlx::query_as(sqlx::AssertSqlSafe(select()))
        .bind(&parent.workspace_id)
        .bind(children_of(&parent))
        .fetch_all(&mut *conn)
        .await?;
    let mut items: Vec<PortalFormItem> = found
        .iter()
        .map(|one| summary(one, &today))
        .filter(|one| one.state != "closed")
        .collect();
    let waits = |state: &str| matches!(state, "waiting" | "renew");
    items.sort_by(|a, b| {
        waits(&b.state)
            .cmp(&waits(&a.state))
            .then_with(|| compare_names(&a.name, &b.name))
            .then_with(|| compare_names(&a.person_name, &b.person_name))
    });
    tx.commit().await?;
    Ok(Json(PortalFormList { forms: items }))
}

/// One form for one child, with any answers already given.
#[utoipa::path(
    get,
    path = "/v1/portal/forms/{formId}/children/{childId}",
    tag = "portal",
    params(
        ("formId" = String, Path, description = "The form"),
        ("childId" = String, Path, description = "The child"),
    ),
    responses(
        (status = 200, body = PortalFormEnvelope),
        (status = 404, description = "Not sent for this parent's child", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::forms) async fn get(
    State(state): State<AppState>,
    parent: Parent,
    Path((form_id, child_id)): Path<(String, String)>,
) -> Result<Json<PortalFormEnvelope>, AppError> {
    record_id(&form_id)?;
    record_id(&child_id)?;
    parent.own_child(&child_id)?;
    let mut tx = TenantTx::begin(&state.pool, &parent.workspace_id).await?;
    let conn = tx.conn();
    purge_form(conn, &form_id).await?;
    let form = read(conn, &parent, &form_id, &child_id).await?;
    tx.commit().await?;
    Ok(Json(PortalFormEnvelope { form }))
}

/// Answer a form for one child, or change an answer where it allows.
#[utoipa::path(
    put,
    path = "/v1/portal/forms/{formId}/children/{childId}",
    tag = "portal",
    params(
        ("formId" = String, Path, description = "The form"),
        ("childId" = String, Path, description = "The child"),
    ),
    request_body(content = Value, description = "answers; consent? for a form that asks for it"),
    responses(
        (status = 200, body = PortalFormEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "Not sent for this parent's child", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Not taking answers, or it does not take changes", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::forms) async fn answer(
    State(state): State<AppState>,
    parent: Parent,
    Path((form_id, child_id)): Path<(String, String)>,
    JsonBody(body): JsonBody,
) -> Result<Json<PortalFormEnvelope>, AppError> {
    record_id(&form_id)?;
    record_id(&child_id)?;
    let patch = input::answer_body(&body)?;
    parent.own_child(&child_id)?;
    let mut tx = TenantTx::begin(&state.pool, &parent.workspace_id).await?;
    let conn = tx.conn();
    purge_form(conn, &form_id).await?;
    let found = present(conn, &parent, &form_id, &child_id, true).await?;
    let today = workspace_now::today(conn, &parent.workspace_id).await?;
    if effective_status(&found.status, found.closes_on.as_deref(), &today) != "open" {
        return Err(
            ApiError::conflict("not-taking-answers", "This form is not taking answers.").into(),
        );
    }
    let (consent, answers) = judge_answers(&found, &patch)?;
    store_response(conn, &parent, &form_id, &found, consent, &answers).await?;
    sqlx::query("update form_recipient set responded_at = now() at time zone 'utc' where id = $1")
        .bind(&found.recipient_id)
        .execute(&mut *conn)
        .await?;
    let form = read(conn, &parent, &form_id, &child_id).await?;
    tx.commit().await?;
    Ok(Json(PortalFormEnvelope { form }))
}

/// Take back consent that was given. What was answered under it is erased with it; the fact that
/// consent was given and then withdrawn is kept for the time the form keeps answers. It works on a
/// closed form too, since nobody should have to wait for a form to reopen to be heard.
#[utoipa::path(
    post,
    path = "/v1/portal/forms/{formId}/children/{childId}/withdraw",
    tag = "portal",
    params(
        ("formId" = String, Path, description = "The form"),
        ("childId" = String, Path, description = "The child"),
    ),
    responses(
        (status = 200, body = PortalFormEnvelope),
        (status = 404, description = "Not sent for this parent's child", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "There is no consent to take back", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::forms) async fn withdraw(
    State(state): State<AppState>,
    parent: Parent,
    Path((form_id, child_id)): Path<(String, String)>,
) -> Result<Json<PortalFormEnvelope>, AppError> {
    record_id(&form_id)?;
    record_id(&child_id)?;
    parent.own_child(&child_id)?;
    let mut tx = TenantTx::begin(&state.pool, &parent.workspace_id).await?;
    let conn = tx.conn();
    purge_form(conn, &form_id).await?;
    let found = present(conn, &parent, &form_id, &child_id, true).await?;
    let asks = asks_consent(
        FormKind::parse(&found.kind).unwrap_or(FormKind::Form),
        &found.consent_text,
    );
    let Some(response) = found
        .response_id
        .as_deref()
        .filter(|_| !found.anonymous && asks && found.response_consent.as_deref() == Some("given"))
    else {
        return Err(ApiError::conflict("no-consent", "There is no consent to take back.").into());
    };
    sqlx::query(
        "update form_response set answers = '{}'::jsonb, consent = 'withdrawn',
            responded_by_user_id = $2, responded_by_name = $3,
            submitted_at = now() at time zone 'utc',
            expires_at = (now() at time zone 'utc') + make_interval(days => $4),
            updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(response)
    .bind(&parent.access.user.id)
    .bind(&parent.access.user.name)
    .bind(found.retention_days)
    .execute(&mut *conn)
    .await?;
    sqlx::query("update form_recipient set responded_at = now() at time zone 'utc' where id = $1")
        .bind(&found.recipient_id)
        .execute(&mut *conn)
        .await?;
    let form = read(conn, &parent, &form_id, &child_id).await?;
    tx.commit().await?;
    Ok(Json(PortalFormEnvelope { form }))
}
