//! Notices: what the institution tells its team and the families of its students, who has opened
//! each one, and who still has to confirm it.
//!
//! `communication.view` reads notices and `communication.edit` writes them, but a draft is seen
//! only by its author and by those who may delete notices (`communication.delete`), who alone see
//! who has read someone else's. Any member of staff opens and confirms the notices addressed to
//! the team; a parent does the same for the families' (`/v1/portal/notices`).

mod authoring;
pub mod input;
mod list;
mod model;
mod policy;
mod readers;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use model::{Notice, NoticeClass, NoticeEnvelope, NoticeList};
pub(crate) use readers::audience::{TO_PARENT, TO_STAFF, classes_of};
pub use readers::reach::{NoticeReach, ReachPerson, ReachTally, Reminded};

use crate::state::AppState;

/// The notice routes, and the portal routes a parent opens and confirms them by.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list::list, authoring::write::create))
        .routes(routes!(
            list::one,
            authoring::write::update,
            authoring::write::remove
        ))
        .routes(routes!(authoring::lifecycle::publish))
        .routes(routes!(authoring::lifecycle::unpublish))
        .routes(routes!(readers::reach::reach))
        .routes(routes!(readers::reach::remind))
        .routes(routes!(readers::receipts::staff_read))
        .routes(routes!(readers::receipts::staff_acknowledge))
        .routes(routes!(readers::receipts::family_read))
        .routes(routes!(readers::receipts::family_acknowledge))
}
