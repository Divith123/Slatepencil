//! Writing drafts. A draft is saved whole and may be unfinished; it is checked in full when it is
//! sent for review. Every write locks the question first, so two people cannot start two drafts or
//! change one that was just sent.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::{PgConnection, types::Json as Jsonb};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::questions::{
    bank::detail::{QuestionEnvelope, read},
    bank::fields::{self, Fields},
    input,
    model::{self, QuestionChoice, VersionRow, assert_subject, may_change, record_event},
    policy::{QuestionsDelete, QuestionsEdit},
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, record_id},
    state::AppState,
};

/// Whether a draft was thrown away with the question it was the only version of.
#[derive(Debug, Serialize, ToSchema)]
pub struct DraftDiscarded {
    /// True when the question went with its only draft.
    pub removed: bool,
}

fn stored(fields: &Fields) -> Jsonb<Vec<QuestionChoice>> {
    Jsonb(
        fields
            .options
            .iter()
            .map(|o| QuestionChoice {
                id: o.id.clone(),
                text: o.text.clone(),
                correct: Some(o.correct),
            })
            .collect(),
    )
}

async fn insert_version(
    conn: &mut PgConnection,
    access: &Access,
    question_id: &str,
    version: i32,
    fields: &Fields,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into question_version (id, workspace_id, question_id, version, stem, explanation, difficulty,
                                       tags, marks, options, created_by_id, created_by_name)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&access.workspace_id)
    .bind(question_id)
    .bind(version)
    .bind(&fields.stem)
    .bind(&fields.explanation)
    .bind(fields.difficulty.as_str())
    .bind(&fields.tags)
    .bind(fields.marks)
    .bind(stored(fields))
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(conn)
    .await?;
    Ok(())
}

async fn touch(conn: &mut PgConnection, id: &str) -> Result<(), sqlx::Error> {
    sqlx::query("update question set updated_at = now() at time zone 'utc' where id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Start a question as a draft.
#[utoipa::path(
    post,
    path = "/v1/questions",
    tag = "questions",
    request_body(content = Value, description = "subjectId, stem, explanation, difficulty, tags, marks, options"),
    responses(
        (status = 201, body = QuestionEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "The subject is not here", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::questions) async fn create(
    State(state): State<AppState>,
    access: Permitted<QuestionsEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<QuestionEnvelope>), AppError> {
    let kept = input::question_body(&body)?;
    let subject_id = kept.text("subjectId").unwrap_or_default();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    assert_subject(conn, &access.workspace_id, subject_id).await?;
    let fields = fields::fields_of(&kept)?;
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into question (id, workspace_id, subject_id, created_by_id, created_by_name)
         values ($1, $2, $3, $4, $5)",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(subject_id)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await?;
    insert_version(conn, &access, &id, 1, &fields).await?;
    record_event(conn, &access, &id, 1, "created", "").await?;
    let question = read(conn, &access, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(QuestionEnvelope { question })))
}

fn open_of(versions: &[VersionRow]) -> Option<&VersionRow> {
    versions
        .iter()
        .find(|v| v.status == "draft" || v.status == "in-review")
}

/// Save the draft, whole; with none open, start the next version. An approved question is revised
/// this way: the approved version stays in force until the new one is.
#[utoipa::path(
    put,
    path = "/v1/questions/{id}/draft",
    tag = "questions",
    params(("id" = String, Path, description = "The question")),
    request_body(content = Value, description = "stem, explanation, difficulty, tags, marks, options"),
    responses(
        (status = 200, body = QuestionEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "Only the writer, or those who oversee the bank, may change a draft", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Retired, or waiting for review", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::questions) async fn save_draft(
    State(state): State<AppState>,
    access: Permitted<QuestionsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<QuestionEnvelope>, AppError> {
    record_id(&id)?;
    let kept = input::fields_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let versions = model::lock(conn, &access.workspace_id, &id).await?;
    let open = open_of(&versions);
    if open.is_none() {
        let retired: bool =
            sqlx::query_scalar("select status = 'retired' from question where id = $1")
                .bind(&id)
                .fetch_one(&mut *conn)
                .await?;
        if retired {
            return Err(ApiError::conflict(
                "question-retired",
                "This question is retired. Put it back in use to revise it.",
            )
            .into());
        }
    }
    match open {
        Some(open) if open.status == "in-review" => {
            return Err(ApiError::conflict(
                "waiting-for-review",
                "This question is waiting for review. Ask for it to be returned first.",
            )
            .into());
        }
        Some(open) => {
            if !may_change(&access, open.created_by_id.as_deref()) {
                return Err(ApiError::Forbidden(
                    "Only the one who is writing this draft, or those who oversee the bank, may change it."
                        .to_owned(),
                )
                .into());
            }
            let fields = fields::fields_of(&kept)?;
            sqlx::query(
                "update question_version set stem = $2, explanation = $3, difficulty = $4, tags = $5,
                        marks = $6, options = $7, review_note = '', updated_at = now() at time zone 'utc'
                  where id = $1",
            )
            .bind(&open.id)
            .bind(&fields.stem)
            .bind(&fields.explanation)
            .bind(fields.difficulty.as_str())
            .bind(&fields.tags)
            .bind(fields.marks)
            .bind(stored(&fields))
            .execute(&mut *conn)
            .await?;
        }
        None => {
            let fields = fields::fields_of(&kept)?;
            let next = versions.iter().map(|v| v.version).max().unwrap_or(0) + 1;
            insert_version(conn, &access, &id, next, &fields).await?;
            record_event(conn, &access, &id, next, "drafted", "").await?;
        }
    }
    touch(conn, &id).await?;
    let question = read(conn, &access, &id).await?;
    tx.commit().await?;
    Ok(Json(QuestionEnvelope { question }))
}

/// Throw the open draft away. A question that was never approved goes with its only draft; one that
/// was keeps the version in force.
#[utoipa::path(
    delete,
    path = "/v1/questions/{id}/draft",
    tag = "questions",
    params(("id" = String, Path, description = "The question")),
    responses(
        (status = 200, body = DraftDiscarded),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "There is no draft to discard", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::questions) async fn discard_draft(
    State(state): State<AppState>,
    access: Permitted<QuestionsEdit>,
    Path(id): Path<String>,
) -> Result<Json<DraftDiscarded>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let versions = model::lock(conn, &access.workspace_id, &id).await?;
    let draft = versions
        .iter()
        .find(|v| v.status == "draft")
        .ok_or_else(|| ApiError::conflict("no-draft", "There is no draft to discard."))?;
    if !may_change(&access, draft.created_by_id.as_deref()) {
        return Err(ApiError::Forbidden(
            "Only the one who is writing this draft, or those who oversee the bank, may discard it."
                .to_owned(),
        )
        .into());
    }
    let removed = versions.len() == 1;
    if removed {
        sqlx::query("delete from question where id = $1")
            .bind(&id)
            .execute(&mut *conn)
            .await?;
    } else {
        sqlx::query("delete from question_version where id = $1")
            .bind(&draft.id)
            .execute(&mut *conn)
            .await?;
        touch(conn, &id).await?;
    }
    tx.commit().await?;
    Ok(Json(DraftDiscarded { removed }))
}

/// Remove a question that was never approved, with its drafts and history.
#[utoipa::path(
    delete,
    path = "/v1/questions/{id}",
    tag = "questions",
    params(("id" = String, Path, description = "The question")),
    responses(
        (status = 204, description = "Removed"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It has been approved, so it is kept", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::questions) async fn remove(
    State(state): State<AppState>,
    access: Permitted<QuestionsDelete>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let versions = model::lock(conn, &access.workspace_id, &id).await?;
    if versions
        .iter()
        .any(|v| v.status == "approved" || v.status == "superseded")
    {
        return Err(ApiError::conflict(
            "question-approved",
            "This question has been approved, so it is kept. Retire it instead.",
        )
        .into());
    }
    sqlx::query("delete from question where id = $1")
        .bind(&id)
        .execute(&mut *conn)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
