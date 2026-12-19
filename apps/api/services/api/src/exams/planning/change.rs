//! Changing an exam while it is a draft, and deleting several.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_academic::exams::ScaleId;
use domain_core::text::escape_braces;
use persistence::tenant::TenantTx;
use serde::Serialize;
use utoipa::ToSchema;

use crate::exams::{
    input,
    list::ExamEnvelope,
    model,
    planning::setup::{NAME_SAID, assert_ordered},
    policy::{ExamsDelete, ExamsEdit},
    results::trail,
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::{Field, JsonBody, ids_of, record_id},
    state::AppState,
};

/// How many exams were deleted.
#[derive(Debug, Serialize, ToSchema)]
pub struct ExamsDeleted {
    /// The number deleted.
    pub deleted: usize,
}

/// Change an exam's name, dates or grading scale (while it is a draft).
#[utoipa::path(
    patch,
    path = "/v1/exams/{id}",
    tag = "exams",
    params(("id" = String, Path, description = "The exam")),
    request_body(content = Value, description = "name?, startDate?, endDate?, gradeScale?"),
    responses(
        (status = 200, body = ExamEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Published, its year is closed, or the name is taken", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::exams) async fn update(
    State(state): State<AppState>,
    access: Permitted<ExamsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<ExamEnvelope>, AppError> {
    record_id(&id)?;
    let kept = input::exam_changes(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = model::lock(conn, &access.workspace_id, &id).await?;
    model::assert_editable(&row)?;
    let this_year = model::this_year(conn).await?;

    let name = match kept.field("name") {
        Field::Missing => None,
        Field::Null => return Err(ApiError::invalid(NAME_SAID).into()),
        Field::Set(value) => {
            let clean = input::clean_name(value.as_str().unwrap_or_default());
            if clean.is_empty() {
                return Err(ApiError::invalid(NAME_SAID).into());
            }
            Some(clean)
        }
    };
    let start = match kept.field("startDate") {
        Field::Missing => None,
        Field::Null => Some(None),
        Field::Set(value) => Some(input::read_date(value, this_year)?),
    };
    let end = match kept.field("endDate") {
        Field::Missing => None,
        Field::Null => Some(None),
        Field::Set(value) => Some(input::read_date(value, this_year)?),
    };
    // `changes.startDate ?? row.startDate`: a date cleared in this request is checked against the old one.
    assert_ordered(
        start
            .clone()
            .flatten()
            .or(row.start_date.clone())
            .as_deref(),
        end.clone().flatten().or(row.end_date.clone()).as_deref(),
    )?;
    let scale = match kept.field("gradeScale") {
        Field::Missing => None,
        Field::Null => Some(ScaleId::Letter),
        Field::Set(value) => Some(input::read_scale(Some(value), ScaleId::Letter)?),
    };
    if name.is_some() || start.is_some() || end.is_some() || scale.is_some() {
        let written = sqlx::query(
            "update exam set name = coalesce($2, name),
                    start_date = case when $3 then $4::date else start_date end,
                    end_date = case when $5 then $6::date else end_date end,
                    grade_scale = coalesce($7, grade_scale),
                    updated_at = now() at time zone 'utc'
              where id = $1",
        )
        .bind(&id)
        .bind(&name)
        .bind(start.is_some())
        .bind(start.flatten())
        .bind(end.is_some())
        .bind(end.flatten())
        .bind(scale.map(ScaleId::as_str))
        .execute(&mut *conn)
        .await;
        if let Err(error) = written {
            return Err(if is_unique_violation(&error) {
                ApiError::conflict(
                    "exam-name-taken",
                    format!(
                        "This {{group}} already has {{an exam}} called {} this year.",
                        escape_braces(&input::name_in(kept.0.get("name")))
                    ),
                )
                .into()
            } else {
                error.into()
            });
        }
    }
    let exam = model::detail(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(ExamEnvelope { exam }))
}

/// Delete several exams at once, with their marks. Refused while any belongs to a closed year.
#[utoipa::path(
    post,
    path = "/v1/exams/delete",
    tag = "exams",
    request_body(content = Value, description = "ids"),
    responses(
        (status = 200, body = ExamsDeleted),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "An exam belongs to a closed year", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::exams) async fn remove_many(
    State(state): State<AppState>,
    access: Permitted<ExamsDelete>,
    JsonBody(body): JsonBody,
) -> Result<Json<ExamsDeleted>, AppError> {
    let ids = ids_of(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let closed: Option<String> = sqlx::query_scalar(
        "select y.name from exam e join academic_year y on y.id = e.academic_year_id
          where e.workspace_id = $1 and e.id = any($2)
            and y.closed_at is not null and y.reopened_at is null
          limit 1",
    )
    .bind(&access.workspace_id)
    .bind(&ids)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(year) = closed {
        return Err(ApiError::conflict(
            "year-closed",
            format!(
                "{{Exam.many}} of {}, which is closed, cannot be deleted. Reopen the year first.",
                escape_braces(&year)
            ),
        )
        .into());
    }
    let removed = trail::delete_exams(conn, &access, &ids).await?;
    tx.commit().await?;
    Ok(Json(ExamsDeleted { deleted: removed }))
}
