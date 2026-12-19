//! Approval workflows: the flows an institution defines, the route a request takes through them,
//! and who may decide a step. These are the rules of `@repo/shared/workflows` and of the legacy
//! `simulate.ts`; nothing here reads a clock or a database.

mod decide;
mod flow;
mod simulate;

pub use decide::{DecideInput, Decider, may_decide_step};
pub use flow::{
    ESCALATIONS, FlowInput, Route, RouteStep, StepInput, case_problems, flow_problems, route_for,
    route_of,
};
pub use simulate::{Escalation, Person, PersonRef, SimulatedStep, Simulation, simulate_flow};

/// The most characters of a flow's name.
pub const NAME_MAX: usize = 80;
/// The most characters of a flow's description.
pub const DESCRIPTION_MAX: usize = 500;
/// The most steps of a flow.
pub const STEPS_MAX: usize = 3;
/// The most characters of a step's name.
pub const STEP_NAME_MAX: usize = 80;
/// The most approvers (roles and people together) of a step.
pub const APPROVERS_MAX: usize = 20;
/// The most characters of a request's title.
pub const TITLE_MAX: usize = 120;
/// The most characters of a request's details.
pub const DETAILS_MAX: usize = 2000;
/// The most characters of a note.
pub const NOTE_MAX: usize = 500;
/// The most hours a step may wait before it is escalated.
pub const ESCALATE_AFTER_MAX: i64 = 720;
