//! One syllabus: reading it and a past version of its plan, adding one and removing one.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::curriculum::{
    input,
    model::{SyllabusEnvelope, SyllabusTopic, find, may_plan, topics_of},
    policy::{CurriculumDelete, CurriculumEdit, CurriculumView},
    syllabus::read::{detail, year_of},
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::{JsonBody, record_id},
    state::AppState,
    timetable::staffing::teaching::teaching_of,
};

/// The topics of one version of a plan.
#[derive(Debug, Serialize, ToSchema)]
pub struct SyllabusTopicList {
    /// The topics, in order.
    pub topics: Vec<SyllabusTopic>,
}

/// One syllabus: the plan in force, its versions and each section's progress.
#[utoipa::path(
    get,
    path = "/v1/curriculum/{id}",
    tag = "curriculum",
    params(("id" = String, Path, description = "The syllabus")),
    responses(
        (status = 200, body = SyllabusEnvelope),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::curriculum) async fn one(
    State(state): State<AppState>,
    access: Permitted<CurriculumView>,
    Path(id): Path<String>,
) -> Result<Json<SyllabusEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let syllabus = detail(tx.conn(), &access, &id).await?;
    Ok(Json(SyllabusEnvelope { syllabus }))
}

/// The topics of one version, as the plan stood then. A draft is read only by those who plan.
#[utoipa::path(
    get,
    path = "/v1/curriculum/{id}/versions/{version}",
    tag = "curriculum",
    params(
        ("id" = String, Path, description = "The syllabus"),
        ("version" = i64, Path, description = "The version number"),
    ),
    responses(
        (status = 200, body = SyllabusTopicList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::curriculum) async fn version(
    State(state): State<AppState>,
    access: Permitted<CurriculumView>,
    Path((id, number)): Path<(String, String)>,
) -> Result<Json<SyllabusTopicList>, AppError> {
    record_id(&id)?;
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    let number = input::parse_int_pipe(&number)?;
    let read = find(conn, ws, &id).await?;
    let found: Option<(String, String)> = sqlx::query_as(
        "select id, status from syllabus_version where syllabus_id = $1 and version = $2",
    )
    .bind(&id)
    .bind(i32::try_from(number).unwrap_or(i32::MAX))
    .fetch_optional(&mut *conn)
    .await?;
    let not_found = || ApiError::not_found("That version was not found.");
    let (version_id, status) = found.ok_or_else(not_found)?;
    if status == "draft" {
        let teaching = teaching_of(conn, ws, &read.class_id, &read.subject_id).await?;
        if !may_plan(&access, &teaching) {
            return Err(not_found().into());
        }
    }
    Ok(Json(SyllabusTopicList {
        topics: topics_of(conn, &version_id).await?,
    }))
}

/// Add a syllabus for a class and subject, with an empty first draft.
#[utoipa::path(
    post,
    path = "/v1/curriculum",
    tag = "curriculum",
    request_body(content = Value, description = "classId, subjectId; yearId? (the current year when left out)"),
    responses(
        (status = 201, body = SyllabusEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The year is closed, or the syllabus exists", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::curriculum) async fn create(
    State(state): State<AppState>,
    access: Permitted<CurriculumEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<SyllabusEnvelope>), AppError> {
    let kept = input::syllabus(&body)?;
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    let year = year_of(conn, ws, kept.text("yearId"))
        .await?
        .ok_or_else(|| ApiError::invalid("Add {an academicYear} first."))?;
    year.editable()?;
    let class_id = kept.text("classId").unwrap_or_default();
    let subject_id = kept.text("subjectId").unwrap_or_default();
    let class: Option<String> =
        sqlx::query_scalar("select id from school_class where id = $1 and workspace_id = $2")
            .bind(class_id)
            .bind(ws)
            .fetch_optional(&mut *conn)
            .await?;
    let subject: Option<String> =
        sqlx::query_scalar("select id from subject where id = $1 and workspace_id = $2")
            .bind(subject_id)
            .bind(ws)
            .fetch_optional(&mut *conn)
            .await?;
    if class.is_none() {
        return Err(ApiError::invalid("That {group} was not found.").into());
    }
    if subject.is_none() {
        return Err(ApiError::invalid("That {subject} was not found.").into());
    }
    let teaching = teaching_of(conn, ws, class_id, subject_id).await?;
    if !may_plan(&access, &teaching) {
        return Err(ApiError::Forbidden(
            "Only someone who teaches it, by the timetable, or who oversees teaching can add it."
                .to_owned(),
        )
        .into());
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into syllabus (id, workspace_id, academic_year_id, class_id, subject_id) values ($1, $2, $3, $4, $5)",
    )
    .bind(&id)
    .bind(ws)
    .bind(&year.id)
    .bind(class_id)
    .bind(subject_id)
    .execute(&mut *conn)
    .await
    .map_err(|error| {
        if is_unique_violation(&error) {
            ApiError::conflict(
                "syllabus-exists",
                "That {group} already has a syllabus for this {subject} this year.",
            )
            .into()
        } else {
            AppError::from(error)
        }
    })?;
    sqlx::query(
        "insert into syllabus_version (id, workspace_id, syllabus_id, version, created_by_name) values ($1, $2, $3, 1, $4)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(ws)
    .bind(&id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await?;
    let syllabus = detail(conn, &access, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(SyllabusEnvelope { syllabus })))
}

/// Remove a syllabus with every version and every mark of coverage.
#[utoipa::path(
    delete,
    path = "/v1/curriculum/{id}",
    tag = "curriculum",
    params(("id" = String, Path, description = "The syllabus")),
    responses(
        (status = 204, description = "Removed"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The year is closed", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::curriculum) async fn remove(
    State(state): State<AppState>,
    access: Permitted<CurriculumDelete>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    record_id(&id)?;
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    find(conn, ws, &id).await?.year().editable()?;
    sqlx::query("delete from syllabus where id = $1 and workspace_id = $2")
        .bind(&id)
        .bind(ws)
        .execute(&mut *conn)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
