//! Setting an assignment, changing its wording or day, and removing one nothing has come in for.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    input,
    model::{HomeworkDetail, Placement, detail, missing},
    policy::{HomeworkDelete, HomeworkEdit, HomeworkView},
    scope::may_teach,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{Field, JsonBody, record_id},
    shared::workspace_now,
    state::AppState,
    timetable::week::place::find_place,
};

/// One assignment with everyone it reaches.
#[derive(Debug, Serialize, ToSchema)]
pub struct HomeworkEnvelope {
    /// The assignment.
    pub homework: HomeworkDetail,
}

/// The assignment named, or a 404 when it is not this institution's.
async fn assignment(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<Placement, AppError> {
    let row: Option<(String, Option<String>, String)> = sqlx::query_as(
        "select class_id, section_id, subject_id from homework_assignment where id = $1 and workspace_id = $2",
    )
    .bind(id)
    .bind(workspace)
    .fetch_optional(conn)
    .await?;
    let (class_id, section_id, subject_id) = row.ok_or_else(missing)?;
    Ok(Placement {
        class: class_id,
        subject: subject_id,
        section: section_id,
    })
}

fn forbidden(what: &str) -> AppError {
    ApiError::Forbidden(format!(
        "Only someone who teaches this {{subject}} to that {{group}}, by the timetable, or who oversees homework can {what}."
    ))
    .into()
}

/// One assignment with everyone it reaches and what has come in from each.
#[utoipa::path(
    get,
    path = "/v1/homework/{id}",
    tag = "homework",
    params(("id" = String, Path, description = "The assignment")),
    responses(
        (status = 200, body = HomeworkEnvelope),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn one(
    State(state): State<AppState>,
    access: Permitted<HomeworkView>,
    Path(id): Path<String>,
) -> Result<Json<HomeworkEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let homework = detail(conn, &access, &id, &today).await?;
    Ok(Json(HomeworkEnvelope { homework }))
}

/// Set one assignment for a class (or one section of it) in one subject. Only someone who teaches
/// the subject to that group by the timetable, or who oversees homework, may.
#[utoipa::path(
    post,
    path = "/v1/homework",
    tag = "homework",
    request_body(content = Value, description = "classId, sectionId?, subjectId, title, dueOn; instructions?"),
    responses(
        (status = 201, body = HomeworkEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn create(
    State(state): State<AppState>,
    access: Permitted<HomeworkEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<HomeworkEnvelope>), AppError> {
    let kept = input::body(&body)?;
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    let place = find_place(conn, ws, kept.text("classId"), kept.text("sectionId")).await?;
    let subject_id = kept.text("subjectId").unwrap_or_default();
    let known: Option<String> =
        sqlx::query_scalar("select id from subject where id = $1 and workspace_id = $2")
            .bind(subject_id)
            .bind(ws)
            .fetch_optional(&mut *conn)
            .await?;
    if known.is_none() {
        return Err(ApiError::invalid("That {subject} was not found.").into());
    }
    let placement = Placement {
        class: place.class_id.clone(),
        subject: subject_id.to_owned(),
        section: place.section_id.clone(),
    };
    if !may_teach(conn, &access, &placement).await? {
        return Err(forbidden("set it"));
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into homework_assignment (id, workspace_id, class_id, section_id, subject_id, title, instructions,
                due_on, assigned_by_id, assigned_by_name)
         values ($1, $2, $3, $4, $5, $6, $7, $8::date, $9, $10)",
    )
    .bind(&id)
    .bind(ws)
    .bind(&place.class_id)
    .bind(&place.section_id)
    .bind(subject_id)
    .bind(kept.text("title").unwrap_or_default())
    .bind(kept.text("instructions").unwrap_or_default())
    .bind(kept.text("dueOn").unwrap_or_default())
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await?;
    let today = workspace_now::today(conn, ws).await?;
    let homework = detail(conn, &access, &id, &today).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(HomeworkEnvelope { homework })))
}

/// Change the wording or the day of the work already set. Correcting the day re-derives what is
/// late and what is missing, because neither is ever stored.
#[utoipa::path(
    patch,
    path = "/v1/homework/{id}",
    tag = "homework",
    params(("id" = String, Path, description = "The assignment")),
    request_body(content = Value, description = "title?, instructions?, dueOn?"),
    responses(
        (status = 200, body = HomeworkEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn update(
    State(state): State<AppState>,
    access: Permitted<HomeworkEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<HomeworkEnvelope>, AppError> {
    record_id(&id)?;
    let kept = input::changes(&body)?;
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    let placement = assignment(conn, ws, &id).await?;
    if !may_teach(conn, &access, &placement).await? {
        return Err(forbidden("change it"));
    }
    if ["title", "instructions", "dueOn"]
        .iter()
        .any(|name| matches!(kept.field(name), Field::Null))
    {
        return Err(ApiError::invalid("A required value is missing.").into());
    }
    sqlx::query(
        "update homework_assignment set title = coalesce($2, title), instructions = coalesce($3, instructions),
                due_on = coalesce($4::date, due_on), updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(&id)
    .bind(kept.text("title"))
    .bind(kept.text("instructions"))
    .bind(kept.text("dueOn"))
    .execute(&mut *conn)
    .await?;
    let today = workspace_now::today(conn, ws).await?;
    let homework = detail(conn, &access, &id, &today).await?;
    tx.commit().await?;
    Ok(Json(HomeworkEnvelope { homework }))
}

/// Remove an assignment that nothing has come in for. Work handed in, returned or excused keeps the
/// record of it, so the assignment stays.
#[utoipa::path(
    delete,
    path = "/v1/homework/{id}",
    tag = "homework",
    params(("id" = String, Path, description = "The assignment")),
    responses(
        (status = 204, description = "Removed"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Work has come in", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn remove(
    State(state): State<AppState>,
    access: Permitted<HomeworkDelete>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    record_id(&id)?;
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    lock_assignment(conn, &access, &id).await?;
    let taken: i64 = sqlx::query_scalar(
        "select count(*) from homework_submission where assignment_id = $1 and (state <> 'assigned' or turn > 0)",
    )
    .bind(&id)
    .fetch_one(&mut *conn)
    .await?;
    if taken > 0 {
        return Err(ApiError::conflict(
            "work-handed-in",
            "Work has come in for this assignment; it cannot be deleted.",
        )
        .into());
    }
    sqlx::query("delete from homework_assignment where id = $1 and workspace_id = $2")
        .bind(&id)
        .bind(ws)
        .execute(&mut *conn)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Holds the assignment as marking holds it, so work cannot come in between a check and a delete.
pub(super) async fn lock_assignment(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
) -> Result<(), AppError> {
    sqlx::query("select 1 from homework_assignment where id = $1 and workspace_id = $2 for update")
        .bind(id)
        .bind(&access.workspace_id)
        .fetch_optional(conn)
        .await?
        .map(|_| ())
        .ok_or_else(missing)
}
