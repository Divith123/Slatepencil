//! Sections of a class: adding, renaming, setting a class teacher and a capacity, and removing.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_academic::classes::SECTIONS_PER_CLASS_MAX;
use domain_core::text::escape_braces;
use persistence::tenant::TenantTx;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    ClassEnvelope,
    input::{self, Change},
    model,
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::{JsonBody, record_id},
    shared::policies::SettingsWorkspace,
    state::AppState,
};

/// The section row and the class it belongs to, if it is this institution's.
async fn find_section(
    conn: &mut PgConnection,
    workspace_id: &str,
    section_id: &str,
) -> Result<(String, String, Option<i32>, Option<String>), AppError> {
    let row: Option<(String, String, Option<i32>, Option<String>)> = sqlx::query_as(
        "select s.class_id, s.name, s.capacity, s.class_teacher_id
           from class_section s join school_class c on c.id = s.class_id
          where s.id = $1 and c.workspace_id = $2",
    )
    .bind(section_id)
    .bind(workspace_id)
    .fetch_optional(conn)
    .await?;
    row.ok_or_else(|| ApiError::not_found("That {section} was not found.").into())
}

/// Add a section to a class.
#[utoipa::path(
    post,
    path = "/v1/classes/{id}/sections",
    tag = "classes",
    params(("id" = String, Path, description = "The class")),
    request_body(content = Value, description = "name: the section's name"),
    responses(
        (status = 201, body = ClassEnvelope),
        (status = 400, description = "No name, too long, or the class already has the most sections", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn add(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<ClassEnvelope>), AppError> {
    record_id(&id)?;
    let name = input::section_name(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    model::find(conn, &access.workspace_id, &id).await?;
    // Held while counting, so two additions at once cannot both pass the cap.
    sqlx::query("select id from school_class where id = $1 for update")
        .bind(&id)
        .fetch_one(&mut *conn)
        .await?;
    let count: i64 = sqlx::query_scalar("select count(*) from class_section where class_id = $1")
        .bind(&id)
        .fetch_one(&mut *conn)
        .await?;
    if usize::try_from(count).unwrap_or(usize::MAX) >= SECTIONS_PER_CLASS_MAX {
        return Err(ApiError::invalid(format!(
            "{{A group}} can have at most {SECTIONS_PER_CLASS_MAX} {{section.many}}."
        ))
        .into());
    }
    let inserted =
        sqlx::query("insert into class_section (id, class_id, name) values ($1, $2, $3)")
            .bind(Uuid::new_v4().to_string())
            .bind(&id)
            .bind(&name)
            .execute(&mut *conn)
            .await;
    if let Err(error) = inserted {
        return Err(if is_unique_violation(&error) {
            ApiError::conflict(
                "exists",
                format!("{{Section}} {} already exists.", escape_braces(&name)),
            )
            .into()
        } else {
            error.into()
        });
    }
    let class = model::get(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(ClassEnvelope { class })))
}

/// Rename a section, set its capacity or its class teacher.
#[utoipa::path(
    patch,
    path = "/v1/classes/sections/{sectionId}",
    tag = "classes",
    params(("sectionId" = String, Path, description = "The section")),
    request_body(content = Value, description = "name?, capacity? (null or empty for no limit), classTeacherId? (null or empty for none)"),
    responses(
        (status = 200, body = ClassEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn update(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(section_id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<ClassEnvelope>, AppError> {
    record_id(&section_id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let (class_id, name, capacity, teacher) =
        find_section(conn, &access.workspace_id, &section_id).await?;
    let changes = input::section_changes(&body)?;

    // A class teacher is a member of this institution, and never a parent in the portal.
    if let Change::Set(Some(member)) = &changes.teacher {
        let found: Option<String> = sqlx::query_scalar("select id from workspace_member where id = $1 and workspace_id = $2 and role <> 'guardian'")
            .bind(member)
            .bind(&access.workspace_id)
            .fetch_optional(&mut *conn)
            .await?;
        if found.is_none() {
            return Err(ApiError::invalid("Choose a member of this workspace.").into());
        }
    }
    if changes.name.is_some() || changes.capacity != Change::Keep || changes.teacher != Change::Keep
    {
        let new_name = changes.name.clone().unwrap_or(name);
        let new_capacity = match changes.capacity {
            Change::Keep => capacity,
            Change::Set(c) => c.and_then(|c| i32::try_from(c).ok()),
        };
        let new_teacher = match changes.teacher.clone() {
            Change::Keep => teacher,
            Change::Set(t) => t,
        };
        let done = sqlx::query("update class_section set name = $2, capacity = $3, class_teacher_id = $4, updated_at = now() at time zone 'utc' where id = $1")
            .bind(&section_id)
            .bind(&new_name)
            .bind(new_capacity)
            .bind(&new_teacher)
            .execute(&mut *conn)
            .await;
        if let Err(error) = done {
            let said = changes
                .name
                .as_deref()
                .map_or_else(String::new, escape_braces);
            return Err(if is_unique_violation(&error) {
                ApiError::conflict("exists", format!("{{Section}} {said} already exists.")).into()
            } else {
                error.into()
            });
        }
    }
    let class = model::get(conn, &access.workspace_id, &class_id).await?;
    tx.commit().await?;
    Ok(Json(ClassEnvelope { class }))
}

/// Remove a section.
#[utoipa::path(
    delete,
    path = "/v1/classes/sections/{sectionId}",
    tag = "classes",
    params(("sectionId" = String, Path, description = "The section")),
    responses(
        (status = 200, description = "The class without the section", body = ClassEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn remove(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(section_id): Path<String>,
) -> Result<Json<ClassEnvelope>, AppError> {
    record_id(&section_id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let (class_id, ..) = find_section(conn, &access.workspace_id, &section_id).await?;
    sqlx::query("delete from class_section where id = $1")
        .bind(&section_id)
        .execute(&mut *conn)
        .await?;
    let class = model::get(conn, &access.workspace_id, &class_id).await?;
    tx.commit().await?;
    Ok(Json(ClassEnvelope { class }))
}
