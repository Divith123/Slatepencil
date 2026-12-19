//! What the workflow routes return.

use domain_operations::workflows::{
    Escalation, PersonRef, Route, SimulatedStep, Simulation, StepInput,
};
use serde::Serialize;
use sqlx::{FromRow, types::Json};
use utoipa::ToSchema;

/// A flow an institution defines.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Flow {
    /// The flow.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// What it is for.
    pub description: String,
    /// Whether a request names an amount, which decides which steps apply.
    pub ask_amount: bool,
    /// Hours before a waiting step is escalated.
    pub escalate_after_hours: Option<i32>,
    /// The role it is escalated to.
    pub escalate_role: Option<String>,
    /// The person it is escalated to.
    pub escalate_member_id: Option<String>,
    /// The steps, in order.
    #[schema(value_type = Vec<Step>)]
    pub steps: Vec<StepInput>,
    /// Whether requests can be started on it.
    pub active: bool,
    /// Requests started on it, running or done.
    pub cases: i64,
    /// Requests running now.
    pub pending: i64,
    /// Who made it.
    pub created_by_name: String,
    /// When it last changed.
    pub updated_at: String,
}

/// One step of a flow.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    /// What it is called.
    pub name: String,
    /// Role ids whose holders may approve it.
    pub roles: Vec<String>,
    /// Members who may approve it besides.
    pub member_ids: Vec<String>,
    /// The step applies only to a request of at least this much (minor units).
    pub applies_from_amount: i64,
}

/// One flow.
#[derive(Debug, Serialize, ToSchema)]
pub struct FlowEnvelope {
    /// The flow.
    pub flow: Flow,
}

/// The flows.
#[derive(Debug, Serialize, ToSchema)]
pub struct FlowList {
    /// The flows by name.
    pub flows: Vec<Flow>,
}

/// What a person who may start a request sees of a flow that is switched on.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Startable {
    /// The flow.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// What it is for.
    pub description: String,
    /// Whether a request must name an amount.
    pub ask_amount: bool,
    /// The names of its steps, not who approves them.
    pub step_names: Vec<String>,
}

/// The flows a request can be started on.
#[derive(Debug, Serialize, ToSchema)]
pub struct StartableList {
    /// The flows that are switched on.
    pub flows: Vec<Startable>,
}

/// A person, named.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Person {
    /// The membership.
    pub id: String,
    /// Their name.
    pub name: String,
}

/// What the viewer may do with a request.
#[derive(Debug, Serialize, ToSchema)]
#[allow(clippy::struct_excessive_bools)] // four independent answers the screen reads by name
pub struct Can {
    /// Decide the step it is at.
    pub decide: bool,
    /// Withdraw it.
    pub cancel: bool,
    /// Hand the step to one more person.
    pub reassign: bool,
    /// Start a stalled step over.
    pub retry: bool,
}

/// A request for approval.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Case {
    /// The request.
    pub id: String,
    /// The flow's name when it started.
    pub flow_name: String,
    /// What is asked.
    pub title: String,
    /// More about it.
    pub details: String,
    /// The amount, in minor units, when the flow asks for one.
    pub amount: Option<i64>,
    /// `pending`, `approved`, `rejected` or `cancelled`.
    pub state: String,
    /// Who asked.
    pub requested_by: Person,
    /// The step it is at, from 1.
    pub step: usize,
    /// How many steps its route has.
    pub step_count: usize,
    /// The name of the step it is at.
    pub step_name: String,
    /// Who may decide the step it is at.
    pub approvers: Vec<Person>,
    /// Times the step has been escalated.
    pub escalations: i32,
    /// It was escalated as far as it goes and nobody has acted.
    pub stalled: bool,
    /// When it was started.
    pub started_at: String,
    /// When it reached its step.
    pub step_started_at: String,
    /// When it was decided.
    pub decided_at: Option<String>,
    /// What the viewer may do with it.
    pub can: Can,
}

/// One thing that happened to a request. History is never changed or removed.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    /// The entry.
    pub id: String,
    /// `started`, `approved`, `rejected`, `escalated`, `stalled`, `reassigned`, `retried` or `cancelled`.
    pub kind: String,
    /// The step it concerned, from 1; null for the request as a whole.
    pub step: Option<i32>,
    /// That step's name.
    pub step_name: String,
    /// Who did it.
    pub actor_name: String,
    /// What they said.
    pub note: String,
    /// When.
    pub at: String,
}

/// A request with its route and everything that happened to it.
#[derive(Debug, Serialize, ToSchema)]
pub struct CaseDetail {
    /// The request, with the steps it went through.
    #[serde(flatten)]
    pub case: Case,
    /// The route it started on, which never changes.
    #[schema(value_type = Object)]
    pub route: Route,
    /// What happened to it, oldest first.
    pub events: Vec<Event>,
}

/// One request.
#[derive(Debug, Serialize, ToSchema)]
pub struct CaseEnvelope {
    /// The request.
    pub case: CaseDetail,
}

/// Requests.
#[derive(Debug, Serialize, ToSchema)]
pub struct CaseQueue {
    /// The requests.
    pub cases: Vec<Case>,
}

/// How many requests are in each state.
#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct Counts {
    /// Waiting.
    pub pending: i64,
    /// Waiting and stalled.
    pub stalled: i64,
    /// Approved.
    pub approved: i64,
    /// Rejected.
    pub rejected: i64,
}

/// A page of requests with the counts.
#[derive(Debug, Serialize, ToSchema)]
pub struct CaseList {
    /// The requests on this page, stalled first.
    pub cases: Vec<Case>,
    /// How many match in all.
    pub total: i64,
    /// How many there are in each state.
    pub counts: Counts,
}

/// Where a request would go.
#[derive(Debug, Serialize, ToSchema)]
pub struct SimulationAnswer {
    /// What the simulation found.
    #[schema(value_type = Object)]
    pub simulation: SimulationBody,
}

/// The shape of a simulation.
#[derive(Debug, Serialize)]
pub struct SimulationBody {
    /// The steps a request of that amount would go through.
    pub steps: Vec<SimulatedStep>,
    /// What would stop a request, in words.
    pub problems: Vec<String>,
    /// Where a waiting step would go.
    pub escalation: Option<Escalation>,
}

impl From<Simulation> for SimulationBody {
    fn from(s: Simulation) -> Self {
        Self {
            steps: s.steps,
            problems: s.problems,
            escalation: s.escalation,
        }
    }
}

impl From<PersonRef> for Person {
    fn from(p: PersonRef) -> Self {
        Self {
            id: p.id,
            name: p.name,
        }
    }
}

/// A member of the team with the facts the rules read.
#[derive(Debug, Clone, FromRow)]
pub struct Member {
    /// The membership.
    pub id: String,
    /// Their name.
    pub name: String,
    /// Their role.
    pub role: String,
}

/// A stored case, as the rules read it.
#[derive(Debug, FromRow)]
pub(super) struct CaseRow {
    pub id: String,
    pub route: Json<Route>,
    pub title: String,
    pub details: String,
    pub amount: Option<i64>,
    pub state: String,
    pub requested_by_id: Option<String>,
    pub requested_by_name: String,
    pub step: i32,
    pub escalations: i32,
    pub round: i32,
    pub stalled: bool,
    pub handed_to: Json<std::collections::HashMap<String, Vec<String>>>,
    pub step_started_at: String,
    pub decided_at: Option<String>,
    pub created_at: String,
}
