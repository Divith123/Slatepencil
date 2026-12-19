//! Adding, renaming and removing classes.

use std::collections::HashSet;

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_academic::classes::Stage;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    ClassEnvelope,
    input::{self, Change, Item},
    model::{self, Class, Row},
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::{Done, JsonBody, ids_of, record_id},
    shared::policies::SettingsWorkspace,
    state::AppState,
};

const MAX_CLASSES_PER_REQUEST: usize = 40;

/// The classes created and the names that were already taken.
#[derive(Debug, Serialize, ToSchema)]
pub(super) struct Created {
    /// The new classes, with their sections.
    pub created: Vec<Class>,
    /// Names that already existed (ignoring case) and were left alone.
    pub skipped: Vec<String>,
}

/// How many classes were removed.
#[derive(Debug, Serialize, ToSchema)]
pub(super) struct Removed {
    /// The number deleted.
    pub removed: u64,
}

/// Add one or several classes, each with the same sections.
#[utoipa::path(
    post,
    path = "/v1/classes",
    tag = "classes",
    request_body(content = Value, description = "names (text or list) or classes [{name, stage?}], stage?, sections?"),
    responses(
        (status = 201, description = "The classes created and the names already taken", body = Created),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn create(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<Created>), AppError> {
    let wanted = input::items(&body)?;
    if wanted.is_empty() {
        return Err(ApiError::invalid("Enter at least one {group} name.").into());
    }
    if wanted.len() > MAX_CLASSES_PER_REQUEST {
        return Err(ApiError::invalid(format!(
            "Add at most {MAX_CLASSES_PER_REQUEST} {{group.many}} at a time."
        ))
        .into());
    }
    let sections = input::sections(&body)?;

    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let existing: Vec<(String, i32)> =
        sqlx::query_as("select name, position from school_class where workspace_id = $1")
            .bind(&access.workspace_id)
            .fetch_all(&mut *conn)
            .await?;
    let taken: HashSet<String> = existing
        .iter()
        .map(|(name, _)| name.to_lowercase())
        .collect();
    let (fresh, skipped): (Vec<Item>, Vec<Item>) = wanted
        .into_iter()
        .partition(|item| !taken.contains(&item.name.to_lowercase()));
    let skipped: Vec<String> = skipped.into_iter().map(|i| i.name).collect();
    if fresh.is_empty() {
        return Ok((
            StatusCode::CREATED,
            Json(Created {
                created: Vec::new(),
                skipped,
            }),
        ));
    }

    let start = existing
        .iter()
        .map(|(_, p)| *p)
        .max()
        .map_or(0, |highest| highest + 1);
    let mut rows = Vec::with_capacity(fresh.len());
    for (offset, item) in fresh.iter().enumerate() {
        let position = start + i32::try_from(offset).unwrap_or(0);
        let id = Uuid::new_v4().to_string();
        let inserted = sqlx::query("insert into school_class (id, workspace_id, name, stage, position) values ($1, $2, $3, $4, $5)")
            .bind(&id)
            .bind(&access.workspace_id)
            .bind(&item.name)
            .bind(item.stage.map(Stage::as_str))
            .bind(position)
            .execute(&mut *conn)
            .await;
        if let Err(error) = inserted {
            return Err(if is_unique_violation(&error) {
                ApiError::conflict("exists", "One of those {group.many} already exists.").into()
            } else {
                error.into()
            });
        }
        for name in &sections {
            sqlx::query("insert into class_section (id, class_id, name) values ($1, $2, $3)")
                .bind(Uuid::new_v4().to_string())
                .bind(&id)
                .bind(name)
                .execute(&mut *conn)
                .await?;
        }
        rows.push(Row {
            id,
            name: item.name.clone(),
            stage: item.stage.map(|s| s.as_str().to_owned()),
            position,
        });
    }
    let created = model::with_sections(conn, rows).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(Created { created, skipped })))
}

/// Rename a class or change its stage.
#[utoipa::path(
    patch,
    path = "/v1/classes/{id}",
    tag = "classes",
    params(("id" = String, Path, description = "The class")),
    request_body(content = Value, description = "name?, stage? (null clears it)"),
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
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<ClassEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let current = model::find(conn, &access.workspace_id, &id).await?;
    let changes = input::class_changes(&body)?;
    if changes.name.is_some() || changes.stage != Change::Keep {
        let name = changes.name.clone().unwrap_or(current.name);
        let new_stage = match changes.stage {
            Change::Keep => current.stage,
            Change::Set(chosen) => chosen.map(|s| s.as_str().to_owned()),
        };
        let done = sqlx::query("update school_class set name = $2, stage = $3, updated_at = now() at time zone 'utc' where id = $1")
            .bind(&id)
            .bind(&name)
            .bind(&new_stage)
            .execute(&mut *conn)
            .await;
        if let Err(error) = done {
            let said = changes.name.as_deref().unwrap_or("That name");
            return Err(if is_unique_violation(&error) {
                ApiError::conflict("exists", format!("{said} already exists.")).into()
            } else {
                error.into()
            });
        }
    }
    let class = model::get(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(ClassEnvelope { class }))
}

/// Deletes the classes unless one has exams. An exam goes with its class, and its papers, marks and
/// the list of who sat it go with the exam, so a class that has exams on record is kept until the
/// exams are deleted on purpose. The classes are locked while this checks: an exam being added to
/// one has to wait, so it cannot slip in unseen.
async fn remove_keeping_exams(
    conn: &mut PgConnection,
    workspace_id: &str,
    ids: &[String],
) -> Result<u64, AppError> {
    let locked: Vec<String> = sqlx::query_scalar(
        "select id from school_class where workspace_id = $1 and id = any($2) for update",
    )
    .bind(workspace_id)
    .bind(ids)
    .fetch_all(&mut *conn)
    .await?;
    if locked.is_empty() {
        return Ok(0);
    }
    let with_exams: i64 = sqlx::query_scalar(
        "select count(distinct class_id) from exam where workspace_id = $1 and class_id = any($2)",
    )
    .bind(workspace_id)
    .bind(&locked)
    .fetch_one(&mut *conn)
    .await?;
    if with_exams > 0 {
        let message = if with_exams == 1 {
            "This {group} has {exam.many} on record, so it cannot be deleted. Delete its {exam.many} first.".to_owned()
        } else {
            format!(
                "{with_exams} of these {{group.many}} have {{exam.many}} on record, so they cannot be deleted. Delete their {{exam.many}} first."
            )
        };
        return Err(ApiError::conflict("has-exams", message).into());
    }
    Ok(sqlx::query("delete from school_class where id = any($1)")
        .bind(&locked)
        .execute(conn)
        .await?
        .rows_affected())
}

/// Delete a class and its sections.
#[utoipa::path(
    delete,
    path = "/v1/classes/{id}",
    tag = "classes",
    params(("id" = String, Path, description = "The class")),
    responses(
        (status = 200, body = Done),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The class has exams on record", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn remove(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(id): Path<String>,
) -> Result<Json<Done>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    model::find(conn, &access.workspace_id, &id).await?;
    remove_keeping_exams(conn, &access.workspace_id, &[id]).await?;
    tx.commit().await?;
    Ok(Json(Done::ok()))
}

/// Delete several classes at once.
#[utoipa::path(
    post,
    path = "/v1/classes/delete",
    tag = "classes",
    request_body(content = Value, description = "ids: the classes to delete"),
    responses(
        (status = 200, body = Removed),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Some have exams on record", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn remove_many(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    JsonBody(body): JsonBody,
) -> Result<Json<Removed>, AppError> {
    let ids = ids_of(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let removed = remove_keeping_exams(tx.conn(), &access.workspace_id, &ids).await?;
    tx.commit().await?;
    Ok(Json(Removed { removed }))
}
