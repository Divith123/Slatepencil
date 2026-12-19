//! Sending a question for review, and the decision on it: approve, or return it with what to change.
//! Only an approved version may be drawn into a paper, and approval is by a second person.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_academic::questions::{OptionFields, QuestionFields, question_problems};
use persistence::tenant::TenantTx;
use sqlx::PgConnection;

use crate::questions::{
    bank::detail::{QuestionEnvelope, read},
    input,
    model::{self, VersionRow, check_approver, may_change, record_event},
    policy::{QuestionsDelete, QuestionsEdit},
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, record_id},
    state::AppState,
};

/// Runs `change` on the version being written or reviewed, with the question locked.
async fn transition<'a>(
    conn: &'a mut PgConnection,
    access: &Access,
    id: &str,
    change: impl AsyncFnOnce(&mut PgConnection, &VersionRow, &[VersionRow]) -> Result<(), AppError>,
) -> Result<(), AppError> {
    let versions = model::lock(conn, &access.workspace_id, id).await?;
    let open = versions
        .iter()
        .find(|v| v.status == "draft" || v.status == "in-review")
        .ok_or_else(|| {
            ApiError::conflict(
                "nothing-waiting",
                "There is nothing waiting: write a new version first.",
            )
        })?;
    change(conn, open, &versions).await?;
    sqlx::query("update question set updated_at = now() at time zone 'utc' where id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Send the draft for review, once it is complete.
#[utoipa::path(
    post,
    path = "/v1/questions/{id}/submit",
    tag = "questions",
    params(("id" = String, Path, description = "The question")),
    responses(
        (status = 200, body = QuestionEnvelope),
        (status = 400, description = "What is missing, in one sentence", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Nothing is waiting, or it is already in review", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::questions) async fn submit(
    State(state): State<AppState>,
    access: Permitted<QuestionsEdit>,
    Path(id): Path<String>,
) -> Result<Json<QuestionEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    transition(conn, &access, &id, async |conn, open, _| {
        if open.status != "draft" {
            return Err(ApiError::conflict(
                "already-in-review",
                "This version is already waiting for review.",
            )
            .into());
        }
        if !may_change(&access, open.created_by_id.as_deref()) {
            return Err(ApiError::Forbidden(
                "Only the one who wrote this draft, or those who oversee the bank, may send it."
                    .to_owned(),
            )
            .into());
        }
        let options: Vec<OptionFields<'_>> = open
            .options
            .0
            .iter()
            .map(|o| OptionFields {
                text: &o.text,
                correct: o.correct.unwrap_or(false),
            })
            .collect();
        let problems = question_problems(&QuestionFields {
            stem: &open.stem,
            explanation: &open.explanation,
            tags: &open.tags,
            marks: i64::from(open.marks),
            options: &options,
        });
        if !problems.is_empty() {
            return Err(ApiError::invalid(problems.join(" ")).into());
        }
        sqlx::query(
            "update question_version set status = 'in-review', submitted_by_id = $2, submitted_by_name = $3,
                    submitted_at = now() at time zone 'utc', review_note = '', updated_at = now() at time zone 'utc'
              where id = $1",
        )
        .bind(&open.id)
        .bind(&access.member_id)
        .bind(&access.user.name)
        .execute(&mut *conn)
        .await?;
        record_event(conn, &access, &id, open.version, "submitted", "").await?;
        Ok(())
    })
    .await?;
    let question = read(conn, &access, &id).await?;
    tx.commit().await?;
    Ok(Json(QuestionEnvelope { question }))
}

/// Approve the version in review, by someone other than its writer.
#[utoipa::path(
    post,
    path = "/v1/questions/{id}/approve",
    tag = "questions",
    params(("id" = String, Path, description = "The question")),
    responses(
        (status = 200, body = QuestionEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "Another person must approve it", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Nothing is in review", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::questions) async fn approve(
    State(state): State<AppState>,
    access: Permitted<QuestionsDelete>,
    Path(id): Path<String>,
) -> Result<Json<QuestionEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    transition(conn, &access, &id, async |conn, open, versions| {
        if open.status != "in-review" {
            return Err(ApiError::conflict(
                "not-in-review",
                "Only a version in review can be approved.",
            )
            .into());
        }
        let self_approved = check_approver(
            conn,
            &access,
            &[open.created_by_id.as_deref(), open.submitted_by_id.as_deref()],
        )
        .await?;
        let old: Vec<String> = versions
            .iter()
            .filter(|v| v.status == "approved")
            .map(|v| v.id.clone())
            .collect();
        sqlx::query("update question_version set status = 'superseded', updated_at = now() at time zone 'utc' where id = any($1)")
            .bind(&old)
            .execute(&mut *conn)
            .await?;
        sqlx::query(
            "update question_version set status = 'approved', reviewed_by_id = $2, reviewed_by_name = $3,
                    reviewed_at = now() at time zone 'utc', self_approved = $4, updated_at = now() at time zone 'utc'
              where id = $1",
        )
        .bind(&open.id)
        .bind(&access.member_id)
        .bind(&access.user.name)
        .bind(self_approved)
        .execute(&mut *conn)
        .await?;
        sqlx::query("update question set approved_version = $2 where id = $1")
            .bind(&id)
            .bind(open.version)
            .execute(&mut *conn)
            .await?;
        let note = if self_approved {
            "Approved by the founder, who wrote it."
        } else {
            ""
        };
        record_event(conn, &access, &id, open.version, "approved", note).await?;
        Ok(())
    })
    .await?;
    let question = read(conn, &access, &id).await?;
    tx.commit().await?;
    Ok(Json(QuestionEnvelope { question }))
}

/// Send the version in review back, saying what to change.
#[utoipa::path(
    post,
    path = "/v1/questions/{id}/return",
    tag = "questions",
    params(("id" = String, Path, description = "The question")),
    request_body(content = Value, description = "note: what needs to change (at most 500 characters)"),
    responses(
        (status = 200, body = QuestionEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Nothing is in review", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::questions) async fn return_to_draft(
    State(state): State<AppState>,
    access: Permitted<QuestionsDelete>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<QuestionEnvelope>, AppError> {
    record_id(&id)?;
    let kept = input::return_body(&body)?;
    let note = kept.text("note").unwrap_or_default().trim().to_owned();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    transition(conn, &access, &id, async |conn, open, _| {
        if open.status != "in-review" {
            return Err(ApiError::conflict(
                "not-in-review",
                "Only a version in review can be returned.",
            )
            .into());
        }
        sqlx::query(
            "update question_version set status = 'draft', review_note = $2, reviewed_by_id = $3,
                    reviewed_by_name = $4, reviewed_at = now() at time zone 'utc', updated_at = now() at time zone 'utc'
              where id = $1",
        )
        .bind(&open.id)
        .bind(&note)
        .bind(&access.member_id)
        .bind(&access.user.name)
        .execute(&mut *conn)
        .await?;
        record_event(conn, &access, &id, open.version, "returned", &note).await?;
        Ok(())
    })
    .await?;
    let question = read(conn, &access, &id).await?;
    tx.commit().await?;
    Ok(Json(QuestionEnvelope { question }))
}

async fn set_retired(
    state: &AppState,
    access: &Access,
    id: &str,
    retired: bool,
) -> Result<Json<QuestionEnvelope>, AppError> {
    record_id(id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row: Option<(String, Option<i32>)> = sqlx::query_as(
        "select status, approved_version from question where id = $1 and workspace_id = $2 for update",
    )
    .bind(id)
    .bind(&access.workspace_id)
    .fetch_optional(&mut *conn)
    .await?;
    let (status, approved) =
        row.ok_or_else(|| ApiError::not_found("That question was not found."))?;
    if (status == "retired") == retired {
        return Err(ApiError::conflict(
            if retired {
                "already-retired"
            } else {
                "already-in-use"
            },
            if retired {
                "This question is already retired."
            } else {
                "This question is already in use."
            },
        )
        .into());
    }
    sqlx::query(
        "update question set status = $2, updated_at = now() at time zone 'utc' where id = $1",
    )
    .bind(id)
    .bind(if retired { "retired" } else { "active" })
    .execute(&mut *conn)
    .await?;
    let kind = if retired { "retired" } else { "reinstated" };
    record_event(conn, access, id, approved.unwrap_or(0), kind, "").await?;
    let question = read(conn, access, id).await?;
    tx.commit().await?;
    Ok(Json(QuestionEnvelope { question }))
}

/// Take a question out of use; papers already drawn keep it.
#[utoipa::path(
    post,
    path = "/v1/questions/{id}/retire",
    tag = "questions",
    params(("id" = String, Path, description = "The question")),
    responses(
        (status = 200, body = QuestionEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Already retired", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::questions) async fn retire(
    State(state): State<AppState>,
    access: Permitted<QuestionsDelete>,
    Path(id): Path<String>,
) -> Result<Json<QuestionEnvelope>, AppError> {
    set_retired(&state, &access, &id, true).await
}

/// Put a retired question back in use.
#[utoipa::path(
    post,
    path = "/v1/questions/{id}/reinstate",
    tag = "questions",
    params(("id" = String, Path, description = "The question")),
    responses(
        (status = 200, body = QuestionEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Already in use", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::questions) async fn reinstate(
    State(state): State<AppState>,
    access: Permitted<QuestionsDelete>,
    Path(id): Path<String>,
) -> Result<Json<QuestionEnvelope>, AppError> {
    set_retired(&state, &access, &id, false).await
}
