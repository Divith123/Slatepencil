//! A flow, the route a request takes through it, and what makes either fit to save.

use serde::{Deserialize, Serialize, Serializer};

use super::{
    APPROVERS_MAX, DESCRIPTION_MAX, DETAILS_MAX, ESCALATE_AFTER_MAX, NAME_MAX, STEP_NAME_MAX,
    STEPS_MAX, TITLE_MAX,
};
use crate::js::{len, trim};

/// How many times one step is escalated before it is left for an administrator.
pub const ESCALATIONS: i32 = 2;

/// Writes a whole number as an integer, as `JSON.stringify` writes it.
#[allow(clippy::trivially_copy_pass_by_ref)] // serde's signature
fn whole<S: Serializer>(value: &f64, out: S) -> Result<S::Ok, S::Error> {
    #[allow(clippy::cast_possible_truncation)]
    if value.is_finite() && value.fract() == 0.0 && value.abs() < 9.0e15 {
        out.serialize_i64(*value as i64)
    } else {
        out.serialize_f64(*value)
    }
}

/// One step of a flow as it is written.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StepInput {
    /// What the step is called.
    pub name: String,
    /// Role ids whose holders may approve it.
    pub roles: Vec<String>,
    /// Members who may approve it besides.
    pub member_ids: Vec<String>,
    /// The step applies only to a request of at least this much (minor units); 0 for all. `NaN`
    /// when the step was written without a number.
    #[serde(serialize_with = "whole")]
    pub applies_from_amount: f64,
}

/// A flow as it is written.
#[derive(Debug, Clone, PartialEq)]
pub struct FlowInput {
    /// What the flow is called.
    pub name: String,
    /// What it is for.
    pub description: String,
    /// Whether a request names an amount, which decides which steps apply.
    pub ask_amount: bool,
    /// Hours before a waiting step is escalated; `None` never escalates.
    pub escalate_after_hours: Option<i64>,
    /// The role a waiting step is escalated to.
    pub escalate_role: Option<String>,
    /// The person a waiting step is escalated to.
    pub escalate_member_id: Option<String>,
    /// The steps, in order.
    pub steps: Vec<StepInput>,
}

fn unique(values: &[String]) -> bool {
    values
        .iter()
        .enumerate()
        .all(|(i, a)| values.iter().take(i).all(|b| a != b))
}

fn step_problems(index: usize, step: &StepInput, problems: &mut Vec<String>) {
    let at = format!("Step {}", index + 1);
    let name = trim(&step.name);
    if name.is_empty() {
        problems.push(format!("{at} needs a name."));
    }
    if len(name) > STEP_NAME_MAX {
        problems.push(format!(
            "{at}: keep the name under {STEP_NAME_MAX} characters."
        ));
    }
    let approvers = step.roles.len() + step.member_ids.len();
    if approvers == 0 {
        problems.push(format!("{at} needs someone to approve it."));
    }
    if approvers > APPROVERS_MAX {
        problems.push(format!("{at}: name at most {APPROVERS_MAX} approvers."));
    }
    if !unique(&step.roles) || !unique(&step.member_ids) {
        problems.push(format!("{at} names the same approver twice."));
    }
    let amount = step.applies_from_amount;
    if !(amount.is_finite() && amount.fract() == 0.0) || amount < 0.0 {
        problems.push(format!(
            "{at}: the amount it starts from cannot be negative."
        ));
    }
    if index == 0
        && amount.to_bits() != 0.0_f64.to_bits()
        && amount.to_bits() != (-0.0_f64).to_bits()
    {
        problems.push("The first step has to apply to every request.".to_owned());
    }
}

/// What is wrong with a flow, in words; empty when it may be saved.
///
/// ```
/// use domain_operations::workflows::{FlowInput, flow_problems};
///
/// let flow = FlowInput {
///     name: String::new(),
///     description: String::new(),
///     ask_amount: false,
///     escalate_after_hours: None,
///     escalate_role: None,
///     escalate_member_id: None,
///     steps: vec![],
/// };
/// assert_eq!(flow_problems(&flow), ["Give the flow a name.", "Add at least one step."]);
/// ```
#[must_use]
pub fn flow_problems(input: &FlowInput) -> Vec<String> {
    let mut problems = Vec::new();
    let name = trim(&input.name);
    if name.is_empty() {
        problems.push("Give the flow a name.".to_owned());
    }
    if len(name) > NAME_MAX {
        problems.push(format!("Keep the name under {NAME_MAX} characters."));
    }
    if len(&input.description) > DESCRIPTION_MAX {
        problems.push(format!(
            "Keep the description under {DESCRIPTION_MAX} characters."
        ));
    }
    if input.steps.is_empty() {
        problems.push("Add at least one step.".to_owned());
    }
    if input.steps.len() > STEPS_MAX {
        problems.push(format!("A flow has at most {STEPS_MAX} steps."));
    }
    for (index, step) in input.steps.iter().enumerate() {
        step_problems(index, step, &mut problems);
    }
    if let Some(hours) = input.escalate_after_hours {
        if !(1..=ESCALATE_AFTER_MAX).contains(&hours) {
            problems.push(format!(
                "Escalate after between 1 and {ESCALATE_AFTER_MAX} hours."
            ));
        }
        if input.escalate_role.is_none() && input.escalate_member_id.is_none() {
            problems.push("Say who a waiting step is escalated to.".to_owned());
        }
    }
    if input.escalate_role.is_some() && input.escalate_member_id.is_some() {
        problems.push("Escalate to a role or to a person, not both.".to_owned());
    }
    if !input.ask_amount && input.steps.iter().any(|s| s.applies_from_amount > 0.0) {
        problems.push(
            "A step cannot depend on an amount when the flow does not ask for one.".to_owned(),
        );
    }
    problems
}

/// What a flow looked like when a case started on it, cut down to the steps that apply.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RouteStep {
    /// What the step is called.
    pub name: String,
    /// Role ids whose holders may approve it.
    pub roles: Vec<String>,
    /// Members who may approve it besides.
    pub member_ids: Vec<String>,
}

/// The route a request keeps from the day it starts; it never changes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Route {
    /// The flow it started on, if that flow still exists.
    pub flow_id: Option<String>,
    /// The flow's name then.
    pub name: String,
    /// Whether the request named an amount.
    pub ask_amount: bool,
    /// Hours before a waiting step is escalated.
    pub escalate_after_hours: Option<i64>,
    /// The role it is escalated to.
    pub escalate_role: Option<String>,
    /// The person it is escalated to.
    pub escalate_member_id: Option<String>,
    /// The steps that apply.
    pub steps: Vec<RouteStep>,
}

/// The steps a request of this amount goes through, with their place in the flow (from 1). A flow
/// that does not ask for an amount sends every request through every step.
///
/// ```
/// use domain_operations::workflows::{StepInput, route_of};
///
/// let step = |from: f64| StepInput {
///     name: "s".into(), roles: vec![], member_ids: vec![], applies_from_amount: from,
/// };
/// let steps = [step(0.0), step(1000.0)];
/// assert_eq!(route_of(&steps, Some(999)).len(), 1);
/// assert_eq!(route_of(&steps, Some(1000))[1].0, 2);
/// ```
#[must_use]
pub fn route_of(steps: &[StepInput], amount: Option<i64>) -> Vec<(usize, &StepInput)> {
    #[allow(clippy::cast_precision_loss)]
    let worth = amount.unwrap_or(0) as f64;
    steps
        .iter()
        .enumerate()
        .map(|(index, step)| (index + 1, step))
        .filter(|(_, step)| worth >= step.applies_from_amount)
        .collect()
}

/// The flow as it is when a case starts on it, cut down to the steps that apply.
///
/// ```
/// use domain_operations::workflows::{FlowInput, StepInput, route_for};
///
/// let flow = FlowInput {
///     name: "Leave".into(), description: String::new(), ask_amount: false,
///     escalate_after_hours: None, escalate_role: None, escalate_member_id: None,
///     steps: vec![StepInput {
///         name: "Head".into(), roles: vec!["admin".into()], member_ids: vec![], applies_from_amount: 0.0,
///     }],
/// };
/// assert_eq!(route_for(&flow, Some("f1"), None).steps.len(), 1);
/// ```
#[must_use]
pub fn route_for(flow: &FlowInput, flow_id: Option<&str>, amount: Option<i64>) -> Route {
    Route {
        flow_id: flow_id.map(str::to_owned),
        name: flow.name.clone(),
        ask_amount: flow.ask_amount,
        escalate_after_hours: flow.escalate_after_hours,
        escalate_role: flow.escalate_role.clone(),
        escalate_member_id: flow.escalate_member_id.clone(),
        steps: route_of(&flow.steps, if flow.ask_amount { amount } else { None })
            .into_iter()
            .map(|(_, step)| RouteStep {
                name: step.name.clone(),
                roles: step.roles.clone(),
                member_ids: step.member_ids.clone(),
            })
            .collect(),
    }
}

/// What is wrong with a request to start a case, in words; empty when it may be made.
///
/// ```
/// use domain_operations::workflows::case_problems;
///
/// assert!(case_problems("New laptop", "", Some(5000.0), true).is_empty());
/// assert_eq!(case_problems("x", "", None, true), ["Enter the amount."]);
/// assert_eq!(case_problems("x", "", Some(1.5), true), ["Enter the amount."]);
/// ```
#[must_use]
pub fn case_problems(
    title: &str,
    details: &str,
    amount: Option<f64>,
    ask_amount: bool,
) -> Vec<String> {
    let mut problems = Vec::new();
    let title = trim(title);
    if title.is_empty() {
        problems.push("Say what you are asking approval for.".to_owned());
    }
    if len(title) > TITLE_MAX {
        problems.push(format!("Keep the title under {TITLE_MAX} characters."));
    }
    if len(details) > DETAILS_MAX {
        problems.push(format!("Keep the details under {DETAILS_MAX} characters."));
    }
    if ask_amount && amount.is_none_or(|a| a.fract() != 0.0 || !a.is_finite() || a <= 0.0) {
        problems.push("Enter the amount.".to_owned());
    }
    if !ask_amount && amount.is_some() {
        problems.push("This flow does not take an amount.".to_owned());
    }
    problems
}
