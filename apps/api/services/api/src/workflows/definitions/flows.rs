//! The flows an institution defines. A flow can be reworded or re-routed at any time; cases
//! already running keep the route they started on. A new flow is paused until it has been tried
//! and switched on.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_operations::workflows::{FlowInput, Person, StepInput, flow_problems};
use persistence::tenant::TenantTx;
use sqlx::{FromRow, PgConnection, types::Json as SqlJson};
use uuid::Uuid;

use crate::workflows::{
    definitions::flow_input::{blank, check, merge},
    input,
    model::{Flow, FlowEnvelope, FlowList, Member, Startable, StartableList},
    policy::SettingsWorkspace,
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::{access::Permitted, kinds::Staff},
    http::{JsonBody, record_id},
    state::AppState,
};

const GONE: &str = "That flow was not found.";

#[derive(FromRow)]
pub(in crate::workflows) struct FlowRow {
    id: String,
    name: String,
    description: String,
    ask_amount: bool,
    escalate_after_hours: Option<i32>,
    escalate_role: Option<String>,
    escalate_member_id: Option<String>,
    steps: SqlJson<Vec<StepInput>>,
    active: bool,
    created_by_name: String,
    updated_at: String,
    cases: i64,
    pending: i64,
}

const FLOW_SELECT: &str = "select f.id, f.name, f.description, f.ask_amount, f.escalate_after_hours, f.escalate_role,
        f.escalate_member_id, f.steps, f.active, f.created_by_name,
        to_char(f.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') as updated_at,
        (select count(*) from workflow_case k where k.flow_id = f.id) as cases,
        (select count(*) from workflow_case k where k.flow_id = f.id and k.state = 'pending') as pending
   from workflow_flow f";

impl FlowRow {
    pub(in crate::workflows) fn input(&self) -> FlowInput {
        FlowInput {
            name: self.name.clone(),
            description: self.description.clone(),
            ask_amount: self.ask_amount,
            escalate_after_hours: self.escalate_after_hours.map(i64::from),
            escalate_role: self.escalate_role.clone(),
            escalate_member_id: self.escalate_member_id.clone(),
            steps: self.steps.0.clone(),
        }
    }

    pub(in crate::workflows) fn into_flow(self) -> Flow {
        Flow {
            id: self.id,
            name: self.name,
            description: self.description,
            ask_amount: self.ask_amount,
            escalate_after_hours: self.escalate_after_hours,
            escalate_role: self.escalate_role,
            escalate_member_id: self.escalate_member_id,
            steps: self.steps.0,
            active: self.active,
            cases: self.cases,
            pending: self.pending,
            created_by_name: self.created_by_name,
            updated_at: self.updated_at,
        }
    }
}

pub(in crate::workflows) async fn find(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<FlowRow, AppError> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{FLOW_SELECT} where f.id = $1 and f.workspace_id = $2"
    )))
    .bind(id)
    .bind(workspace)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| ApiError::not_found(GONE).into())
}

pub(in crate::workflows) async fn all(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<Vec<FlowRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{FLOW_SELECT} where f.workspace_id = $1 order by lower(f.name), f.id"
    )))
    .bind(workspace)
    .fetch_all(conn)
    .await
}

/// The first thing wrong with a flow, as a 400.
pub(in crate::workflows) fn refuse(input: &FlowInput) -> Result<(), AppError> {
    match flow_problems(input).into_iter().next() {
        Some(first) => Err(ApiError::invalid(first).into()),
        None => Ok(()),
    }
}

fn named(done: Result<sqlx::postgres::PgQueryResult, sqlx::Error>) -> Result<(), AppError> {
    match done {
        Ok(_) => Ok(()),
        Err(error) if is_unique_violation(&error) => Err(ApiError::conflict(
            "already-exists",
            "There is already a flow with that name.",
        )
        .into()),
        Err(error) => Err(error.into()),
    }
}

pub(in crate::workflows) fn people(team: &[Member]) -> Vec<Person> {
    team.iter()
        .map(|m| Person {
            id: m.id.clone(),
            name: m.name.clone(),
            role: m.role.clone(),
        })
        .collect()
}

/// The flows a request can be started on.
#[utoipa::path(
    get,
    path = "/v1/approvals/flows",
    tag = "workflows",
    responses(
        (status = 200, body = StartableList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workflows) async fn startable(
    State(state): State<AppState>,
    staff: Staff,
) -> Result<Json<StartableList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &staff.workspace_id).await?;
    let flows = all(tx.conn(), &staff.workspace_id).await?;
    Ok(Json(StartableList {
        flows: flows
            .into_iter()
            .filter(|f| f.active)
            .map(|f| Startable {
                id: f.id,
                name: f.name,
                description: f.description,
                ask_amount: f.ask_amount,
                step_names: f.steps.0.into_iter().map(|s| s.name).collect(),
            })
            .collect(),
    }))
}

/// The flows, with how many requests each has had.
#[utoipa::path(
    get,
    path = "/v1/workflows/flows",
    tag = "workflows",
    responses(
        (status = 200, body = FlowList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workflows) async fn list(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
) -> Result<Json<FlowList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let flows = all(tx.conn(), &access.workspace_id).await?;
    Ok(Json(FlowList {
        flows: flows.into_iter().map(FlowRow::into_flow).collect(),
    }))
}

/// One flow.
#[utoipa::path(
    get,
    path = "/v1/workflows/flows/{id}",
    tag = "workflows",
    params(("id" = String, Path, description = "The flow")),
    responses(
        (status = 200, body = FlowEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workflows) async fn one(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(id): Path<String>,
) -> Result<Json<FlowEnvelope>, AppError> {
    let id = record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let flow = find(tx.conn(), &access.workspace_id, id).await?.into_flow();
    Ok(Json(FlowEnvelope { flow }))
}

/// Define a flow; it starts paused.
#[utoipa::path(
    post,
    path = "/v1/workflows/flows",
    tag = "workflows",
    request_body(content = Value, description = "name, description?, askAmount?, escalateAfterHours?, escalateRole?, escalateMemberId?, steps"),
    responses(
        (status = 201, body = FlowEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "One of the people named is not on the team", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "There is already a flow with that name", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workflows) async fn create(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<FlowEnvelope>), AppError> {
    let body = input::flow_body(&body)?;
    let flow = merge(&blank(), &body)?;
    refuse(&flow)?;
    let id = Uuid::new_v4().to_string();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    check(conn, &access.workspace_id, &flow).await?;
    let done = sqlx::query(
        "insert into workflow_flow (id, workspace_id, name, description, ask_amount, escalate_after_hours,
                                    escalate_role, escalate_member_id, steps, created_by_id, created_by_name,
                                    created_at, updated_at)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, now() at time zone 'utc', now() at time zone 'utc')",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(&flow.name)
    .bind(&flow.description)
    .bind(flow.ask_amount)
    .bind(flow.escalate_after_hours.and_then(|h| i32::try_from(h).ok()))
    .bind(&flow.escalate_role)
    .bind(&flow.escalate_member_id)
    .bind(SqlJson(&flow.steps))
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await;
    named(done)?;
    let flow = find(conn, &access.workspace_id, &id).await?.into_flow();
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(FlowEnvelope { flow })))
}

/// Change a flow; requests already running keep the route they started on.
#[utoipa::path(
    put,
    path = "/v1/workflows/flows/{id}",
    tag = "workflows",
    params(("id" = String, Path, description = "The flow")),
    request_body(content = Value, description = "Any of name, description, askAmount, escalateAfterHours, escalateRole, escalateMemberId, steps"),
    responses(
        (status = 200, body = FlowEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "There is already a flow with that name", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workflows) async fn update(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<FlowEnvelope>, AppError> {
    let id = record_id(&id)?;
    let body = input::flow_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let current = find(conn, &access.workspace_id, id).await?;
    let flow = merge(&current.input(), &body)?;
    refuse(&flow)?;
    check(conn, &access.workspace_id, &flow).await?;
    let done = sqlx::query(
        "update workflow_flow
            set name = $3, description = $4, ask_amount = $5, escalate_after_hours = $6, escalate_role = $7,
                escalate_member_id = $8, steps = $9, updated_at = now() at time zone 'utc'
          where id = $1 and workspace_id = $2",
    )
    .bind(id)
    .bind(&access.workspace_id)
    .bind(&flow.name)
    .bind(&flow.description)
    .bind(flow.ask_amount)
    .bind(flow.escalate_after_hours.and_then(|h| i32::try_from(h).ok()))
    .bind(&flow.escalate_role)
    .bind(&flow.escalate_member_id)
    .bind(SqlJson(&flow.steps))
    .execute(&mut *conn)
    .await;
    named(done)?;
    let flow = find(conn, &access.workspace_id, id).await?.into_flow();
    tx.commit().await?;
    Ok(Json(FlowEnvelope { flow }))
}

/// Remove a flow that nobody has made a request on.
#[utoipa::path(
    delete,
    path = "/v1/workflows/flows/{id}",
    tag = "workflows",
    params(("id" = String, Path, description = "The flow")),
    responses(
        (status = 204, description = "Removed"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Requests were made on it", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workflows) async fn remove(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let locked: Option<String> = sqlx::query_scalar(
        "select id from workflow_flow where id = $1 and workspace_id = $2 for update",
    )
    .bind(id)
    .bind(&access.workspace_id)
    .fetch_optional(&mut *conn)
    .await?;
    if locked.is_none() {
        return Err(ApiError::not_found(GONE).into());
    }
    let used: i64 = sqlx::query_scalar("select count(*) from workflow_case where flow_id = $1")
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
    if used > 0 {
        return Err(ApiError::conflict(
            "still-in-use",
            "Requests were made on it, so it is kept. Pause it instead.",
        )
        .into());
    }
    sqlx::query("delete from workflow_flow where id = $1")
        .bind(id)
        .execute(&mut *conn)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
