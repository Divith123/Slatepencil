//! Writing blueprints: one is written as a draft, approved by a second person, and from then on it
//! does not change; a different paper needs a different blueprint.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_academic::questions::{BlueprintRule, blueprint_problems};
use domain_core::text::cut_utf16;
use persistence::tenant::TenantTx;
use sqlx::types::Json as Jsonb;
use uuid::Uuid;

use crate::questions::{
    bank::fields,
    blueprint::blueprints::{BlueprintEnvelope, NOT_FOUND, find, read},
    input,
    model::{assert_subject, check_approver, may_change},
    policy::{QuestionsDelete, QuestionsEdit},
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::{JsonBody, record_id},
    state::AppState,
};

const NAME_TAKEN: &str = "A blueprint with that name already exists for this {subject}.";
const FROZEN: &str = "An approved blueprint does not change. Make a copy to change it.";
const GONE: &str = "Only a draft blueprint can be removed. Retire an approved one instead.";

fn name_taken(error: sqlx::Error) -> AppError {
    if is_unique_violation(&error) {
        ApiError::conflict("blueprint-name-taken", NAME_TAKEN).into()
    } else {
        error.into()
    }
}

/// Start a blueprint as a draft.
#[utoipa::path(
    post,
    path = "/v1/question-blueprints",
    tag = "questions",
    request_body(content = Value, description = "subjectId, name, rules: [{ tag, difficulty, count }]"),
    responses(
        (status = 201, body = BlueprintEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "The subject is not here", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The subject already has a blueprint of that name", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::questions) async fn create(
    State(state): State<AppState>,
    access: Permitted<QuestionsEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<BlueprintEnvelope>), AppError> {
    let kept = input::blueprint_body(&body)?;
    let subject_id = kept.text("subjectId").unwrap_or_default();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    assert_subject(conn, &access.workspace_id, subject_id).await?;
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into paper_blueprint (id, workspace_id, subject_id, name, rules, created_by_id, created_by_name)
         values ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(subject_id)
    .bind(fields::name_in(&kept))
    .bind(Jsonb(fields::rules_of(&kept)))
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await
    .map_err(name_taken)?;
    let blueprint = read(conn, &access, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(BlueprintEnvelope { blueprint })))
}

/// Change a draft blueprint.
#[utoipa::path(
    put,
    path = "/v1/question-blueprints/{id}",
    tag = "questions",
    params(("id" = String, Path, description = "The blueprint")),
    request_body(content = Value, description = "name, rules: [{ tag, difficulty, count }]"),
    responses(
        (status = 200, body = BlueprintEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "Only the writer, or those who oversee the bank, may change it", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It is approved, or the name is taken", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::questions) async fn update(
    State(state): State<AppState>,
    access: Permitted<QuestionsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<BlueprintEnvelope>, AppError> {
    record_id(&id)?;
    let kept = input::blueprint_fields(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = find(conn, &access.workspace_id, &id).await?;
    if row.status != "draft" {
        return Err(ApiError::conflict("blueprint-approved", FROZEN).into());
    }
    if !may_change(&access, row.created_by_id.as_deref()) {
        return Err(ApiError::Forbidden(
            "Only the one who wrote this blueprint, or those who oversee the bank, may change it."
                .to_owned(),
        )
        .into());
    }
    let changed = sqlx::query(
        "update paper_blueprint set name = $2, rules = $3, updated_at = now() at time zone 'utc'
          where id = $1 and status = 'draft'",
    )
    .bind(&id)
    .bind(fields::name_in(&kept))
    .bind(Jsonb(fields::rules_of(&kept)))
    .execute(&mut *conn)
    .await
    .map_err(name_taken)?
    .rows_affected();
    if changed == 0 {
        return Err(ApiError::conflict("blueprint-approved", FROZEN).into());
    }
    let blueprint = read(conn, &access, &id).await?;
    tx.commit().await?;
    Ok(Json(BlueprintEnvelope { blueprint }))
}

/// Approve a draft blueprint, by someone other than its writer, once its rules make sense.
#[utoipa::path(
    post,
    path = "/v1/question-blueprints/{id}/approve",
    tag = "questions",
    params(("id" = String, Path, description = "The blueprint")),
    responses(
        (status = 200, body = BlueprintEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "Another person must approve it", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It is not a draft", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::questions) async fn approve(
    State(state): State<AppState>,
    access: Permitted<QuestionsDelete>,
    Path(id): Path<String>,
) -> Result<Json<BlueprintEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    sqlx::query("select 1 from paper_blueprint where id = $1 and workspace_id = $2 for update")
        .bind(&id)
        .bind(&access.workspace_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| ApiError::not_found(NOT_FOUND))?;
    let row = find(conn, &access.workspace_id, &id).await?;
    if row.status != "draft" {
        return Err(
            ApiError::conflict("not-a-draft", "Only a draft blueprint can be approved.").into(),
        );
    }
    let problems = blueprint_problems(&row.rules.0);
    if !problems.is_empty() {
        return Err(ApiError::invalid(problems.join(" ")).into());
    }
    let self_approved = check_approver(conn, &access, &[row.created_by_id.as_deref()]).await?;
    sqlx::query(
        "update paper_blueprint set status = 'approved', approved_by_id = $2, approved_by_name = $3,
                approved_at = now() at time zone 'utc', self_approved = $4, updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(&id)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .bind(self_approved)
    .execute(&mut *conn)
    .await?;
    let blueprint = read(conn, &access, &id).await?;
    tx.commit().await?;
    Ok(Json(BlueprintEnvelope { blueprint }))
}

/// Retire an approved blueprint; papers drawn from it stay.
#[utoipa::path(
    post,
    path = "/v1/question-blueprints/{id}/retire",
    tag = "questions",
    params(("id" = String, Path, description = "The blueprint")),
    responses(
        (status = 200, body = BlueprintEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It is not approved", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::questions) async fn retire(
    State(state): State<AppState>,
    access: Permitted<QuestionsDelete>,
    Path(id): Path<String>,
) -> Result<Json<BlueprintEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = find(conn, &access.workspace_id, &id).await?;
    let sentence = "Only an approved blueprint can be retired.";
    if row.status != "approved" {
        return Err(ApiError::conflict("not-approved", sentence).into());
    }
    sqlx::query(
        "update paper_blueprint set status = 'retired', updated_at = now() at time zone 'utc'
          where id = $1 and status = 'approved'",
    )
    .bind(&id)
    .execute(&mut *conn)
    .await?;
    let blueprint = read(conn, &access, &id).await?;
    tx.commit().await?;
    Ok(Json(BlueprintEnvelope { blueprint }))
}

/// Make a draft copy, to change what an approved blueprint says.
#[utoipa::path(
    post,
    path = "/v1/question-blueprints/{id}/copy",
    tag = "questions",
    params(("id" = String, Path, description = "The blueprint")),
    responses(
        (status = 200, body = BlueprintEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Twenty copies already exist", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::questions) async fn copy(
    State(state): State<AppState>,
    access: Permitted<QuestionsEdit>,
    Path(id): Path<String>,
) -> Result<Json<BlueprintEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = find(conn, &access.workspace_id, &id).await?;
    let copy = Uuid::new_v4().to_string();
    for attempt in 1..=20 {
        let suffix = if attempt > 1 {
            format!(" {attempt}")
        } else {
            String::new()
        };
        let name = cut_utf16(&format!("{} (copy{suffix})", row.name), 120);
        let made: Option<String> = sqlx::query_scalar(
            "insert into paper_blueprint (id, workspace_id, subject_id, name, rules, created_by_id, created_by_name)
             values ($1, $2, $3, $4, $5, $6, $7)
             on conflict do nothing returning id",
        )
        .bind(&copy)
        .bind(&access.workspace_id)
        .bind(&row.subject_id)
        .bind(&name)
        .bind(Jsonb::<Vec<BlueprintRule>>(row.rules.0.clone()))
        .bind(&access.member_id)
        .bind(&access.user.name)
        .fetch_optional(&mut *conn)
        .await?;
        if made.is_some() {
            let blueprint = read(conn, &access, &copy).await?;
            tx.commit().await?;
            return Ok(Json(BlueprintEnvelope { blueprint }));
        }
    }
    Err(ApiError::conflict(
        "too-many-copies",
        "Rename the copies you have before making another.",
    )
    .into())
}

/// Remove a draft blueprint.
#[utoipa::path(
    delete,
    path = "/v1/question-blueprints/{id}",
    tag = "questions",
    params(("id" = String, Path, description = "The blueprint")),
    responses(
        (status = 204, description = "Removed"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It is not a draft", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::questions) async fn remove(
    State(state): State<AppState>,
    access: Permitted<QuestionsEdit>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = find(conn, &access.workspace_id, &id).await?;
    if row.status != "draft" {
        return Err(ApiError::conflict("not-a-draft", GONE).into());
    }
    if !may_change(&access, row.created_by_id.as_deref()) {
        return Err(ApiError::Forbidden(
            "Only the one who wrote this blueprint, or those who oversee the bank, may remove it."
                .to_owned(),
        )
        .into());
    }
    let removed = sqlx::query("delete from paper_blueprint where id = $1 and status = 'draft'")
        .bind(&id)
        .execute(&mut *conn)
        .await?
        .rows_affected();
    if removed == 0 {
        return Err(ApiError::conflict("not-a-draft", GONE).into());
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
