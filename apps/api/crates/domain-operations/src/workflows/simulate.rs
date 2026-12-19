//! Where a request would go, without starting one.

use serde::Serialize;

use super::{ESCALATIONS, FlowInput, route_of};

/// A member of the institution's team, as the simulation reads them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    /// Their membership.
    pub id: String,
    /// Their name.
    pub name: String,
    /// The role they hold.
    pub role: String,
}

/// A person named in an answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PersonRef {
    /// Their membership.
    pub id: String,
    /// Their name.
    pub name: String,
}

impl From<&Person> for PersonRef {
    fn from(person: &Person) -> Self {
        Self {
            id: person.id.clone(),
            name: person.name.clone(),
        }
    }
}

/// One step of the simulated route.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SimulatedStep {
    /// The step's place in the flow, from 1.
    pub step: usize,
    /// Its name.
    pub name: String,
    /// Who could approve it.
    pub approvers: Vec<PersonRef>,
}

/// Where a waiting step would be escalated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Escalation {
    /// Hours after which.
    pub after_hours: i64,
    /// To whom.
    pub to: Vec<PersonRef>,
    /// How many times a step is escalated before it is left for an administrator.
    pub limit: i32,
}

/// The result of trying a flow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Simulation {
    /// The steps a request of that amount would go through.
    pub steps: Vec<SimulatedStep>,
    /// What would stop a request, in words; empty when it would run.
    pub problems: Vec<String>,
    /// Where a waiting step would go.
    pub escalation: Option<Escalation>,
}

/// Whether each step can be given to a different person, since nobody approves two steps of the
/// same request.
fn distinct_people(steps: &[Vec<&Person>], index: usize, used: &mut Vec<String>) -> bool {
    let Some(candidates) = steps.get(index) else {
        return true;
    };
    for one in candidates {
        if used.contains(&one.id) {
            continue;
        }
        used.push(one.id.clone());
        let found = distinct_people(steps, index + 1, used);
        used.pop();
        if found {
            return true;
        }
    }
    false
}

/// Where a request of this amount from this person would go, with no side effects: who could
/// approve each step, what would stop it, and where a waiting step would be escalated.
///
/// ```
/// use domain_operations::workflows::{FlowInput, Person, StepInput, simulate_flow};
///
/// let flow = FlowInput {
///     name: "Leave".into(), description: String::new(), ask_amount: false,
///     escalate_after_hours: None, escalate_role: None, escalate_member_id: None,
///     steps: vec![StepInput {
///         name: "Head".into(), roles: vec!["admin".into()], member_ids: vec![], applies_from_amount: 0.0,
///     }],
/// };
/// let team = [Person { id: "m1".into(), name: "Asha".into(), role: "admin".into() }];
/// assert!(simulate_flow(&team, &flow, None, Some("m2")).problems.is_empty());
/// assert_eq!(simulate_flow(&team, &flow, None, Some("m1")).problems.len(), 1);
/// ```
#[must_use]
pub fn simulate_flow(
    team: &[Person],
    flow: &FlowInput,
    amount: Option<i64>,
    requester_id: Option<&str>,
) -> Simulation {
    let route = route_of(&flow.steps, if flow.ask_amount { amount } else { None });
    let mut problems = Vec::new();
    let names = |step: &super::StepInput, one: &Person| {
        step.roles.contains(&one.role) || step.member_ids.contains(&one.id)
    };
    let candidates: Vec<Vec<&Person>> = route
        .iter()
        .map(|(_, step)| {
            team.iter()
                .filter(|one| Some(one.id.as_str()) != requester_id && names(step, one))
                .collect()
        })
        .collect();

    for ((place, step), able) in route.iter().zip(&candidates) {
        if !team.iter().any(|one| names(step, one)) {
            problems.push(format!(
                "No one holds the role or is named for step {place}."
            ));
        } else if able.is_empty() {
            problems.push(format!(
                "No one other than the person asking can approve step {place}."
            ));
        }
    }
    if problems.is_empty() && !distinct_people(&candidates, 0, &mut Vec::new()) {
        problems.push(
            "Two steps can only be approved by the same person, and nobody approves two steps."
                .to_owned(),
        );
    }

    let targets: Option<Vec<&Person>> = flow.escalate_after_hours.map(|_| {
        team.iter()
            .filter(|one| {
                Some(one.id.as_str()) != requester_id
                    && (flow.escalate_role.as_deref() == Some(one.role.as_str())
                        || flow.escalate_member_id.as_deref() == Some(one.id.as_str()))
            })
            .collect()
    });
    if targets.as_ref().is_some_and(Vec::is_empty) {
        problems.push("No one other than the person asking is there to escalate to.".to_owned());
    }

    Simulation {
        steps: route
            .iter()
            .zip(&candidates)
            .map(|((place, step), able)| SimulatedStep {
                step: *place,
                name: step.name.clone(),
                approvers: able.iter().map(|one| PersonRef::from(*one)).collect(),
            })
            .collect(),
        problems,
        escalation: flow.escalate_after_hours.map(|after_hours| Escalation {
            after_hours,
            to: targets
                .unwrap_or_default()
                .iter()
                .map(|one| PersonRef::from(*one))
                .collect(),
            limit: ESCALATIONS,
        }),
    }
}
