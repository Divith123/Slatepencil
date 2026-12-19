//! Switching a flow on and off, and trying one without starting a request.

use axum::{
    Json,
    extract::{Path, State},
};
use domain_operations::workflows::{flow_problems, simulate_flow};
use persistence::tenant::TenantTx;
use serde_json::Value;

use crate::workflows::{
    definitions::flow_input::{blank, check, merge},
    definitions::flows::{find, people, refuse},
    input,
    model::{FlowEnvelope, SimulationAnswer, SimulationBody},
    policy::SettingsWorkspace,
    reading::people::team_of,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, record_id},
    state::AppState,
};
use api_contract::ApiError;

/// Switches a flow on or off. Switching on needs a flow fit to run and each of its steps to have
/// someone to approve it.
async fn set_active(
    state: &AppState,
    access: &Access,
    id: &str,
    active: bool,
) -> Result<Json<FlowEnvelope>, AppError> {
    let id = record_id(id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = find(conn, &access.workspace_id, id).await?;
    if active {
        let flow = row.input();
        refuse(&flow)?;
        let team = team_of(conn, &access.workspace_id).await?;
        #[allow(clippy::cast_possible_truncation)]
        let highest = flow
            .steps
            .iter()
            .map(|s| s.applies_from_amount)
            .fold(0.0_f64, f64::max) as i64;
        let all_steps = simulate_flow(
            &people(&team),
            &flow,
            flow.ask_amount.then_some(highest),
            None,
        );
        if let Some(first) = all_steps.problems.into_iter().next() {
            return Err(ApiError::conflict("not-ready", first).into());
        }
    }
    sqlx::query(
        "update workflow_flow set active = $3, updated_at = now() at time zone 'utc' where id = $1 and workspace_id = $2",
    )
    .bind(id)
    .bind(&access.workspace_id)
    .bind(active)
    .execute(&mut *conn)
    .await?;
    let flow = find(conn, &access.workspace_id, id).await?.into_flow();
    tx.commit().await?;
    Ok(Json(FlowEnvelope { flow }))
}

/// Switch a flow on, so requests can be started on it.
#[utoipa::path(
    post,
    path = "/v1/workflows/flows/{id}/activate",
    tag = "workflows",
    params(("id" = String, Path, description = "The flow")),
    responses(
        (status = 200, body = FlowEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "A step has nobody to approve it", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workflows) async fn activate(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(id): Path<String>,
) -> Result<Json<FlowEnvelope>, AppError> {
    set_active(&state, &access, &id, true).await
}

/// Pause a flow; requests already running carry on.
#[utoipa::path(
    post,
    path = "/v1/workflows/flows/{id}/pause",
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
pub(in crate::workflows) async fn pause(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(id): Path<String>,
) -> Result<Json<FlowEnvelope>, AppError> {
    set_active(&state, &access, &id, false).await
}

/// Where a request would go, without starting one. Nothing is written.
async fn simulate(
    state: &AppState,
    access: &Access,
    saved: Option<&str>,
    body: &Value,
) -> Result<Json<SimulationAnswer>, AppError> {
    let body = input::simulate_body(body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let base = match saved {
        Some(id) => find(conn, &access.workspace_id, id).await?.input(),
        None => blank(),
    };
    let sent = match body.get("flow") {
        Some(flow @ Value::Object(_)) => input::flow_body(flow)?,
        _ => serde_json::Map::new(),
    };
    let flow = merge(&base, &sent)?;
    let problems = flow_problems(&flow);
    if !problems.is_empty() {
        return Ok(Json(SimulationAnswer {
            simulation: SimulationBody {
                steps: Vec::new(),
                problems,
                escalation: None,
            },
        }));
    }
    check(conn, &access.workspace_id, &flow).await?;
    let team = team_of(conn, &access.workspace_id).await?;
    let amount = body.get("amount").and_then(Value::as_i64);
    let requester = body
        .get("requesterId")
        .and_then(Value::as_str)
        .map_or(access.member_id.as_str(), |r| r);
    let simulation = simulate_flow(&people(&team), &flow, amount, Some(requester));
    Ok(Json(SimulationAnswer {
        simulation: simulation.into(),
    }))
}

/// Try a flow that is not saved yet; nothing is written.
#[utoipa::path(
    post,
    path = "/v1/workflows/flows/simulate",
    tag = "workflows",
    request_body(content = Value, description = "flow: the flow as written; amount?; requesterId?"),
    responses(
        (status = 200, body = SimulationAnswer),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "One of the people named is not on the team", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workflows) async fn trial(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    JsonBody(body): JsonBody,
) -> Result<Json<SimulationAnswer>, AppError> {
    simulate(&state, &access, None, &body).await
}

/// Try a saved flow for an amount and a requester; nothing is written.
#[utoipa::path(
    post,
    path = "/v1/workflows/flows/{id}/simulate",
    tag = "workflows",
    params(("id" = String, Path, description = "The flow")),
    request_body(content = Value, description = "amount?; requesterId?; flow?: changes to try"),
    responses(
        (status = 200, body = SimulationAnswer),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workflows) async fn simulate_saved(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<SimulationAnswer>, AppError> {
    let id = record_id(&id)?;
    simulate(&state, &access, Some(id), &body).await
}
