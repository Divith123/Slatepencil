//! `GET /v1/tasks`: the open tasks handed to the person signed in, wherever in the institution
//! they were made.

use authz::roles::can;
use axum::{Json, extract::State};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use super::{
    model::overdue,
    target::{KINDS, kind_of_stored},
};
use crate::{error::AppError, extract::kinds::Staff, shared::workspace_now, state::AppState};

/// One open task of the signed-in person's, with the record it belongs to.
#[derive(Debug, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct MyTask {
    /// The task.
    pub id: String,
    /// What to do.
    pub title: String,
    /// More about it.
    pub body: String,
    /// `todo` or `in-progress`.
    pub status: String,
    /// The day it is due.
    pub due_on: Option<String>,
    /// Open and past its due day.
    #[sqlx(skip)]
    pub overdue: bool,
    /// `student`, `staff` or `applicant`.
    pub target_type: String,
    /// The record.
    pub target_id: String,
    /// The record's name.
    pub record_name: String,
    /// Whether the person may edit the record it belongs to.
    #[sqlx(skip)]
    pub can_edit: bool,
}

/// The person's open tasks.
#[derive(Debug, Serialize, ToSchema)]
pub struct MyTasks {
    /// Nearest due day first.
    pub tasks: Vec<MyTask>,
    /// Today at the institution.
    pub today: String,
}

/// The open tasks given to the signed-in person, nearest due day first.
///
/// Only tasks on the kinds of record the person's role may see are listed; a role that may see
/// none gets none, not every task.
#[utoipa::path(
    get,
    path = "/v1/tasks",
    tag = "records",
    responses(
        (status = 200, body = MyTasks),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn mine(
    State(state): State<AppState>,
    access: Staff,
) -> Result<Json<MyTasks>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let types: Vec<&str> = KINDS
        .iter()
        .filter(|kind| can(&access.role, kind.view))
        .map(|kind| kind.name)
        .collect();
    if types.is_empty() {
        return Ok(Json(MyTasks {
            tasks: Vec::new(),
            today,
        }));
    }
    let mut tasks: Vec<MyTask> = sqlx::query_as(
        "select t.id, t.title, t.body, t.status, t.due_on::text as due_on, t.target_type, t.target_id,
                coalesce(trim(s.first_name || ' ' || s.last_name),
                         trim(a.first_name || ' ' || a.last_name),
                         trim(m.first_name || ' ' || m.last_name), '') as record_name
           from record_task t
           left join student s on t.target_type = 'student' and t.target_id = s.id and s.workspace_id = $1
           left join applicant a on t.target_type = 'applicant' and t.target_id = a.id and a.workspace_id = $1
           left join staff_member m on t.target_type = 'staff' and t.target_id = m.id and m.workspace_id = $1
          where t.workspace_id = $1 and t.assignee_id = $2 and t.status <> 'done' and t.target_type = any($3)
          order by t.due_on asc nulls last, t.created_at desc, t.id asc",
    )
    .bind(&access.workspace_id)
    .bind(&access.member_id)
    .bind(&types)
    .fetch_all(conn)
    .await?;
    for task in &mut tasks {
        task.overdue = overdue(&task.status, task.due_on.as_deref(), &today);
        task.can_edit =
            kind_of_stored(&task.target_type).is_some_and(|k| can(&access.role, k.edit));
    }
    Ok(Json(MyTasks { tasks, today }))
}
