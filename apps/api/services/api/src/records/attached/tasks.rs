//! Tasks on a record: added, given to someone on the team, ticked off, and removed.

use api_contract::ApiError;
use authz::roles::PORTAL_ROLE;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::json;
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::records::{
    fields::{TaskValues, read_task},
    input,
    model::{Task, TaskRow, task_columns},
    target::{Edit, Record, Target, View, require_change},
};
use crate::{
    error::AppError,
    extract::access::Access,
    http::{Done, JsonBody, record_id},
    shared::activity::{self, Entry, esc},
    shared::workspace_now,
    state::AppState,
};

/// The tasks on a record.
#[derive(Debug, Serialize, ToSchema)]
pub struct TaskList {
    /// Open work first, by the day it is due (undated last); finished work after, latest first.
    pub tasks: Vec<Task>,
}

/// One task.
#[derive(Debug, Serialize, ToSchema)]
pub struct TaskEnvelope {
    /// The task.
    pub task: Task,
}

fn missing() -> AppError {
    ApiError::not_found("That task was not found.").into()
}

async fn find(
    conn: &mut PgConnection,
    access: &Access,
    target: &Target,
    id: &str,
) -> Result<TaskRow, AppError> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} from record_task
          where workspace_id = $1 and target_type = $2 and target_id = $3 and id = $4 for update",
        task_columns()
    )))
    .bind(&access.workspace_id)
    .bind(target.kind.name)
    .bind(&target.id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(missing)
}

/// The member a task is given to, who must be on the institution's team (a parent never is).
async fn assignee(
    conn: &mut PgConnection,
    workspace: &str,
    member: &str,
) -> Result<(String, String), AppError> {
    let found: Option<(String, String)> = sqlx::query_as(
        r#"select m.id, u.name from workspace_member m join "user" u on u.id = m.user_id
            where m.id = $1 and m.workspace_id = $2 and m.role <> $3"#,
    )
    .bind(member)
    .bind(workspace)
    .bind(PORTAL_ROLE)
    .fetch_optional(conn)
    .await?;
    found.ok_or_else(|| ApiError::not_found("That person is not on your team.").into())
}

/// Tasks on the record: open ones first, by due day.
#[utoipa::path(
    get,
    path = "/v1/records/{target}/{id}/tasks",
    tag = "records",
    params(
        ("target" = String, Path, description = "students, staff or applicants"),
        ("id" = String, Path, description = "The record"),
    ),
    responses(
        (status = 200, body = TaskList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::records) async fn list(
    State(state): State<AppState>,
    rec: Record<View>,
) -> Result<Json<TaskList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &rec.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &rec.workspace_id).await?;
    let rows: Vec<TaskRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} from record_task
          where workspace_id = $1 and target_type = $2 and target_id = $3
          order by (status = 'done'), due_on asc nulls last, created_at desc, id asc",
        task_columns()
    )))
    .bind(&rec.workspace_id)
    .bind(rec.target.kind.name)
    .bind(&rec.target.id)
    .fetch_all(&mut *conn)
    .await?;
    let tasks = rows
        .into_iter()
        .map(|row| row.present(&rec.access, &rec.target, &today))
        .collect();
    Ok(Json(TaskList { tasks }))
}

/// Add a task, optionally given to someone on the team.
#[utoipa::path(
    post,
    path = "/v1/records/{target}/{id}/tasks",
    tag = "records",
    params(
        ("target" = String, Path, description = "students, staff or applicants"),
        ("id" = String, Path, description = "The record"),
    ),
    request_body(content = Value, description = "title; body?, status?, dueOn?, assigneeId?"),
    responses(
        (status = 201, body = TaskEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such record, or the person is not on the team", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::records) async fn create(
    State(state): State<AppState>,
    rec: Record<Edit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<TaskEnvelope>), AppError> {
    let kept = input::task_body(&body)?;
    let values = read_task(&kept.0, true).map_err(ApiError::invalid)?;
    let mut tx = TenantTx::begin(&state.pool, &rec.workspace_id).await?;
    let conn = tx.conn();
    let given = match values.assignee_id.clone().flatten() {
        Some(member) => Some(assignee(conn, &rec.workspace_id, &member).await?),
        None => None,
    };
    let status = values.status.clone().unwrap_or_else(|| "todo".to_owned());
    let id = Uuid::new_v4().to_string();
    let title = values.title.clone().unwrap_or_default();
    let due = values.due_on.clone().flatten();
    sqlx::query(
        "insert into record_task (id, workspace_id, target_type, target_id, title, body, status, due_on,
                assignee_id, assignee_name, completed_at, created_by_id, created_by_name, created_at, updated_at)
         values ($1, $2, $3, $4, $5, $6, $7, $8::date, $9, $10,
                 case when $7 = 'done' then now() at time zone 'utc' end, $11, $12,
                 now() at time zone 'utc', now() at time zone 'utc')",
    )
    .bind(&id)
    .bind(&rec.workspace_id)
    .bind(rec.target.kind.name)
    .bind(&rec.target.id)
    .bind(&title)
    .bind(values.body.clone().unwrap_or_default())
    .bind(&status)
    .bind(due.as_deref())
    .bind(given.as_ref().map(|g| g.0.as_str()))
    .bind(given.as_ref().map_or_default(|g| g.1.as_str()))
    .bind(&rec.member_id)
    .bind(&rec.user.name)
    .execute(&mut *conn)
    .await?;
    activity::log(
        conn,
        &rec.access,
        &Entry {
            target_type: rec.target.kind.name,
            target_id: &rec.target.id,
            kind: "task.created",
            summary: format!(
                "added the task “{}”{}",
                esc(&title),
                given
                    .as_ref()
                    .map_or_else(String::new, |g| esc(&format!(" for {}", g.1)))
            ),
            details: json!({"taskId": id, "dueOn": due}),
        },
    )
    .await?;
    let today = workspace_now::today(conn, &rec.workspace_id).await?;
    let row = find(conn, &rec.access, &rec.target, &id).await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(TaskEnvelope {
            task: row.present(&rec.access, &rec.target, &today),
        }),
    ))
}

/// What a change does to the row; whether it changed anything.
async fn apply(
    conn: &mut PgConnection,
    rec: &Record<Edit>,
    current: &TaskRow,
    values: &TaskValues,
) -> Result<bool, AppError> {
    let given = match &values.assignee_id {
        Some(Some(member)) => Some(Some(assignee(conn, &rec.workspace_id, member).await?)),
        Some(None) => Some(None),
        None => None,
    };
    let status_changed = values
        .status
        .as_deref()
        .filter(|status| *status != current.status);
    let touched = values.title.is_some()
        || values.body.is_some()
        || values.due_on.is_some()
        || given.is_some()
        || status_changed.is_some();
    if !touched {
        return Ok(false);
    }
    let (assignee_id, assignee_name) = given
        .clone()
        .flatten()
        .map_or((None, String::new()), |(id, name)| (Some(id), name));
    sqlx::query(
        "update record_task set
            title = coalesce($2::text, title), body = coalesce($3::text, body),
            due_on = case when $8 then $4::date else due_on end,
            assignee_id = case when $9 then $5::text else assignee_id end,
            assignee_name = case when $9 then $6::text else assignee_name end,
            status = coalesce($7::text, status),
            completed_at = case when $7::text is null then completed_at
                                when $7::text = 'done' then now() at time zone 'utc' end,
            updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(&current.id)
    .bind(values.title.as_deref())
    .bind(values.body.as_deref())
    .bind(values.due_on.clone().flatten())
    .bind(assignee_id)
    .bind(assignee_name)
    .bind(status_changed)
    .bind(values.due_on.is_some())
    .bind(given.is_some())
    .execute(conn)
    .await?;
    Ok(true)
}

/// Change a task, tick it off or hand it on.
///
/// Anyone who may edit the record can tick a task off or hand it to someone; rewriting or
/// re-dating it belongs to whoever added it and to administrators.
#[utoipa::path(
    patch,
    path = "/v1/records/{target}/{id}/tasks/{taskId}",
    tag = "records",
    params(
        ("target" = String, Path, description = "students, staff or applicants"),
        ("id" = String, Path, description = "The record"),
        ("taskId" = String, Path, description = "The task"),
    ),
    request_body(content = Value, description = "title?, body?, status?, dueOn?, assigneeId?: what is left out is kept"),
    responses(
        (status = 200, body = TaskEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::records) async fn change(
    State(state): State<AppState>,
    rec: Record<Edit>,
    Path((_, _, task_id)): Path<(String, String, String)>,
    JsonBody(body): JsonBody,
) -> Result<Json<TaskEnvelope>, AppError> {
    record_id(&task_id)?;
    let kept = input::task_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &rec.workspace_id).await?;
    let conn = tx.conn();
    let current = find(conn, &rec.access, &rec.target, &task_id).await?;
    let values = read_task(&kept.0, false).map_err(ApiError::invalid)?;
    if values.title.is_some() || values.body.is_some() || values.due_on.is_some() {
        require_change(
            &rec.access,
            current.created_by_id.as_deref(),
            rec.target.kind,
        )?;
    }
    let changed = apply(conn, &rec, &current, &values).await?;
    let row = find(conn, &rec.access, &rec.target, &task_id).await?;
    if changed && values.status.as_deref() == Some("done") && current.status != "done" {
        activity::log(
            conn,
            &rec.access,
            &Entry {
                target_type: rec.target.kind.name,
                target_id: &rec.target.id,
                kind: "task.completed",
                summary: format!("completed the task “{}”", esc(&row.title)),
                details: json!({"taskId": row.id}),
            },
        )
        .await?;
    }
    let today = workspace_now::today(conn, &rec.workspace_id).await?;
    tx.commit().await?;
    Ok(Json(TaskEnvelope {
        task: row.present(&rec.access, &rec.target, &today),
    }))
}

/// Delete a task.
#[utoipa::path(
    delete,
    path = "/v1/records/{target}/{id}/tasks/{taskId}",
    tag = "records",
    params(
        ("target" = String, Path, description = "students, staff or applicants"),
        ("id" = String, Path, description = "The record"),
        ("taskId" = String, Path, description = "The task"),
    ),
    responses(
        (status = 200, body = Done),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::records) async fn remove(
    State(state): State<AppState>,
    rec: Record<Edit>,
    Path((_, _, task_id)): Path<(String, String, String)>,
) -> Result<Json<Done>, AppError> {
    record_id(&task_id)?;
    let mut tx = TenantTx::begin(&state.pool, &rec.workspace_id).await?;
    let conn = tx.conn();
    let current = find(conn, &rec.access, &rec.target, &task_id).await?;
    require_change(
        &rec.access,
        current.created_by_id.as_deref(),
        rec.target.kind,
    )?;
    sqlx::query("delete from record_task where id = $1")
        .bind(&task_id)
        .execute(&mut *conn)
        .await?;
    activity::log(
        conn,
        &rec.access,
        &Entry {
            target_type: rec.target.kind.name,
            target_id: &rec.target.id,
            kind: "task.deleted",
            summary: format!("deleted the task “{}”", esc(&current.title)),
            details: json!({}),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Json(Done::ok()))
}
