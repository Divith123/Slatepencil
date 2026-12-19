//! Approval workflows: processes an institution defines for things that need a sign-off, run as
//! cases that move through one to three approval steps. A case keeps the route it started on,
//! every move is recorded with who made it, nobody approves their own case, and a step that waits
//! too long is escalated a bounded number of times.
//!
//! Two sides: `/v1/approvals` for the people who make requests and decide them (any member of
//! staff; who may decide a given step is worked out from the flow and the case), and
//! `/v1/workflows` for those who run the institution (defining the flows, trying them, switching
//! them on, and stepping in when a request is stuck).

mod definitions;
pub mod input;
mod model;
pub mod policy;
mod reading;
mod steps;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use model::{
    Case, CaseDetail, CaseEnvelope, CaseList, CaseQueue, Flow, FlowEnvelope, FlowList, Member,
    SimulationAnswer, Startable, StartableList, Step,
};

use crate::state::AppState;

/// The routes of this module.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(definitions::flows::startable))
        .routes(routes!(reading::cases::queue, steps::actions::start))
        .routes(routes!(reading::cases::one))
        .routes(routes!(steps::decide::decide))
        .routes(routes!(steps::actions::cancel))
        .routes(routes!(
            definitions::flows::list,
            definitions::flows::create
        ))
        .routes(routes!(definitions::flow_actions::trial))
        .routes(routes!(
            definitions::flows::one,
            definitions::flows::update,
            definitions::flows::remove
        ))
        .routes(routes!(definitions::flow_actions::activate))
        .routes(routes!(definitions::flow_actions::pause))
        .routes(routes!(definitions::flow_actions::simulate_saved))
        .routes(routes!(reading::cases::list))
        .routes(routes!(steps::stepping_in::reassign))
        .routes(routes!(steps::stepping_in::retry))
}
