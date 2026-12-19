//! The hostel: buildings, rooms and beds, who sleeps where, tonight's roll and leaves.

mod estate;
pub mod input;
mod leave;
mod model;
mod policy;
mod residents;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use estate::buildings::{HostelBuildingList, HostelDeleted};
pub use leave::leaves::{HostelLeave, HostelLeaveList};
pub use model::{HostelBed, HostelBuilding, HostelOccupant, HostelRoom};
pub use residents::roll_call::{HostelNightCounts, HostelNightRow, HostelRollCall};
pub use residents::stays::{HostelCandidate, HostelCandidateList, HostelStay, HostelStayList};

use crate::state::AppState;

/// The hostel routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(estate::buildings::list, estate::buildings::create))
        .routes(routes!(estate::buildings::update))
        .routes(routes!(estate::buildings::remove))
        .routes(routes!(estate::rooms::create))
        .routes(routes!(estate::rooms::update))
        .routes(routes!(estate::rooms::remove))
        .routes(routes!(estate::beds::create))
        .routes(routes!(estate::beds::update))
        .routes(routes!(estate::beds::remove))
        .routes(routes!(
            residents::stays::list,
            residents::stays_write::check_in
        ))
        .routes(routes!(residents::stays::candidates))
        .routes(routes!(residents::stays_write::move_to))
        .routes(routes!(residents::stays_write::check_out))
        .routes(routes!(
            residents::roll_call::roll_call,
            residents::roll_call::mark
        ))
        .routes(routes!(leave::leaves::list, leave::leaves::request))
        .routes(routes!(leave::leaves_decision::decide))
        .routes(routes!(leave::leaves_decision::cancel))
}
