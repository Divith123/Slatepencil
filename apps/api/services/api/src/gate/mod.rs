//! Visitors, pickups and the gate log: who is inside, the visits planned, children handed over,
//! who may collect each child, and the security log of it all.

mod clock;
mod custody;
mod handover;
mod history;
pub mod input;
mod model;
mod policy;
mod visitors;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use custody::permission_model::{PickupChild, PickupGuardian, PickupPermission};
pub use custody::pickups::{PickupChildList, PickupPermissionList};
pub use custody::pickups_write::PickupPermissionsMade;
pub use handover::lookup::{GateLookupList, GateReleaseList};
pub use handover::release_model::{
    GateAuthorised, GateLookup, GateOut, GateRelease, GateReleaseResult,
};
pub use history::events::GateEventList;
pub use model::{GateAppointment, GateEvent, GateToday, GateVisit, IssuedPass};
pub use visitors::passes::GateAppointmentList;
pub use visitors::visits::GateVisitList;

use crate::state::AppState;

/// The gate's and the pickups' routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(visitors::visits::today))
        .routes(routes!(visitors::visits::list, visitors::visits::walk_in))
        .routes(routes!(visitors::arrive::arrive))
        .routes(routes!(visitors::visits::leave))
        .routes(routes!(visitors::passes::list, visitors::passes::issue))
        .routes(routes!(visitors::passes::cancel))
        .routes(routes!(handover::lookup::lookup))
        .routes(routes!(handover::release::release))
        .routes(routes!(handover::lookup::releases_list))
        .routes(routes!(handover::returned::returned))
        .routes(routes!(handover::resolve::resolve))
        .routes(routes!(history::events::events))
        .routes(routes!(
            custody::pickups::permissions,
            custody::pickups_write::add
        ))
        .routes(routes!(custody::pickups_write::authorise_guardians))
        .routes(routes!(custody::pickups_write::revoke))
        .routes(routes!(custody::pickups::children))
}
