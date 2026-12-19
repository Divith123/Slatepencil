//! Requests from parents and staff: leave, certificates, fee queries, transport changes, corrected
//! details, complaints and anything else.
//!
//! What a person reads in the module, and may decide, follows the type of each request
//! (`routing`): the people who already own that part of the institution decide it, and a complaint
//! is kept to those who run the institution. Every change writes its line on the timeline in the
//! same transaction, so the history is never missing a step.

mod access;
mod handling;
pub mod input;
mod list;
mod model;
mod parents;
mod policy;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use access::routing::Abilities;
pub use list::{Handler, Handlers, RequestCounts, RequestList};
pub use model::{CertificateRef, Request, RequestDetail, RequestEnvelope, Update};
pub use parents::portal_model::{PortalRequest, PortalRequestEnvelope, PortalRequestList};

use crate::state::AppState;

/// The request routes, and the portal routes a parent raises them by.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list::list, handling::create::create))
        .routes(routes!(list::counts))
        .routes(routes!(list::handlers))
        .routes(routes!(list::get, handling::actions::remove))
        .routes(routes!(handling::actions::assign))
        .routes(routes!(handling::actions::comment))
        .routes(routes!(handling::decide::decide))
        .routes(routes!(handling::actions::escalate))
        .routes(routes!(handling::decide::reopen))
        .routes(routes!(handling::actions::withdraw))
        .routes(routes!(parents::portal::list, parents::portal::create))
        .routes(routes!(parents::portal::comment))
        .routes(routes!(parents::portal::withdraw))
}
