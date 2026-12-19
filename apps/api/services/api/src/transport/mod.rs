//! Routes, stops and vehicles: the fleet, the roads it runs, who has a seat on each, and the roll
//! of a trip.

mod daily;
pub mod input;
mod model;
mod network;
mod policy;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use daily::boarding::{TransportRider, TransportRoster};
pub use daily::vehicles::{TransportDeleted, TransportVehicleList};
pub use model::{TransportRoute, TransportStop, TransportVehicle};
pub use network::roads::TransportRouteList;
pub use network::seats::{TransportAllocation, TransportAllocationList, TransportDetached};

use crate::state::AppState;

/// The transport routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(daily::vehicles::list, daily::vehicles::create))
        .routes(routes!(daily::vehicles::update))
        .routes(routes!(daily::vehicles::remove))
        .routes(routes!(network::roads::list, network::roads::create))
        .routes(routes!(network::roads::update))
        .routes(routes!(network::roads::remove))
        .routes(routes!(network::seats::list, network::seats::attach))
        .routes(routes!(network::seats::detach))
        .routes(routes!(daily::boarding::roster, daily::boarding::mark))
}
