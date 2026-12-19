//! A flow as it is written: what a body says laid over what is stored (`flow-input.ts`).

use api_contract::ApiError;
use authz::roles::ROLES;
use domain_operations::{
    js::trim,
    workflows::{FlowInput, STEPS_MAX, StepInput},
};
use serde_json::{Map, Value};
use sqlx::PgConnection;

use crate::workflows::reading::people::team_of;
use crate::{
    error::AppError,
    integrations::fields::{present, text},
};

const NOT_A_STEP: &str = "A step was not written as a step.";

fn strings(value: Option<&Value>) -> Vec<String> {
    value.and_then(Value::as_array).map_or_default(|items| {
        items
            .iter()
            .filter_map(Value::as_str)
            .map(|s| trim(s).to_owned())
            .collect()
    })
}

/// The steps as they arrive from a screen, made into steps. Anything that is not a step is refused.
fn read_steps(raw: &[Value]) -> Result<Vec<StepInput>, ApiError> {
    if raw.len() > STEPS_MAX {
        return Err(ApiError::invalid(format!(
            "A flow has at most {STEPS_MAX} steps."
        )));
    }
    raw.iter()
        .map(|entry| {
            let one = entry
                .as_object()
                .ok_or_else(|| ApiError::invalid(NOT_A_STEP))?;
            Ok(StepInput {
                name: one
                    .get("name")
                    .and_then(Value::as_str)
                    .map_or_default(|s| trim(s).to_owned()),
                roles: strings(one.get("roles")),
                member_ids: strings(one.get("memberIds")),
                applies_from_amount: one
                    .get("appliesFromAmount")
                    .and_then(Value::as_f64)
                    .unwrap_or(f64::NAN),
            })
        })
        .collect()
}

/// A flow with nothing in it yet.
pub(in crate::workflows) fn blank() -> FlowInput {
    FlowInput {
        name: String::new(),
        description: String::new(),
        ask_amount: false,
        escalate_after_hours: None,
        escalate_role: None,
        escalate_member_id: None,
        steps: Vec::new(),
    }
}

/// What a body says laid over a flow. Part of a flow may be sent alone.
///
/// # Errors
///
/// 400 for more steps than a flow has, or an entry that is not a step.
pub(in crate::workflows) fn merge(
    base: &FlowInput,
    body: &Map<String, Value>,
) -> Result<FlowInput, ApiError> {
    let set = |name: &str, stored: &Option<String>| {
        if body.contains_key(name) {
            text(body, name).map(str::to_owned)
        } else {
            stored.clone()
        }
    };
    Ok(FlowInput {
        name: text(body, "name").map_or_else(|| base.name.clone(), str::to_owned),
        description: text(body, "description")
            .map_or_else(|| base.description.clone(), str::to_owned),
        ask_amount: present(body, "askAmount")
            .and_then(Value::as_bool)
            .unwrap_or(base.ask_amount),
        escalate_after_hours: if body.contains_key("escalateAfterHours") {
            body.get("escalateAfterHours").and_then(Value::as_i64)
        } else {
            base.escalate_after_hours
        },
        escalate_role: set("escalateRole", &base.escalate_role),
        escalate_member_id: set("escalateMemberId", &base.escalate_member_id),
        steps: match body.get("steps") {
            None | Some(Value::Null) => base.steps.clone(),
            Some(Value::Array(raw)) => read_steps(raw)?,
            Some(_) => return Err(ApiError::invalid(NOT_A_STEP)),
        },
    })
}

/// Roles must be real roles and people must belong to this institution's team.
///
/// # Errors
///
/// 400 for a role that does not exist, 404 for a person who is not on the team.
pub(in crate::workflows) async fn check(
    conn: &mut PgConnection,
    workspace: &str,
    input: &FlowInput,
) -> Result<(), AppError> {
    let roles = input
        .steps
        .iter()
        .flat_map(|s| s.roles.iter())
        .chain(input.escalate_role.iter());
    if roles
        .into_iter()
        .any(|r| !ROLES.iter().any(|known| known.id == r))
    {
        return Err(ApiError::invalid("One of those roles does not exist.").into());
    }
    let mut named: Vec<&String> = input
        .steps
        .iter()
        .flat_map(|s| s.member_ids.iter())
        .chain(input.escalate_member_id.iter())
        .collect();
    named.sort();
    named.dedup();
    if named.is_empty() {
        return Ok(());
    }
    let team = team_of(conn, workspace).await?;
    if named.iter().any(|n| !team.iter().any(|m| &m.id == *n)) {
        return Err(ApiError::not_found("One of those people was not found.").into());
    }
    Ok(())
}
