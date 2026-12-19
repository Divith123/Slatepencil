//! What a parent sees: their children, fees and receipts, attendance, the week's lessons, the
//! notices addressed to guardians, and the school's side of who is invited to the portal.
//!
//! A parent reaches only students whose guardian record carries their verified address
//! (`Parent::own_child`); anyone else's student is not found. Results and report cards are read
//! through the exams and report-card modules' own reads, so a parent sees exactly what the school
//! sees, once it is published or shared.

mod account;
mod family;
pub mod input;
mod model;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use account::access::{GuardianAccess, GuardianAccessList};
pub use account::invite::{InviteResult, InviteSkipped};
pub use family::fees::{PortalCharge, PortalFees, PortalPayment, PortalReceiptEnvelope};
pub use family::records::{
    PortalAttendanceCounts, PortalAttendanceDay, PortalAttendanceMonth, PortalLesson, PortalPeriod,
    PortalTimetable,
};
pub use family::results::{PortalReleasedCard, PortalResults};
pub use model::{
    PortalCardAttendance, PortalCardFees, PortalChild, PortalChildCard, PortalChildEnvelope,
    PortalMe, PortalNotice, PortalNoticeList, PortalOverview, PortalSchool,
};

use crate::state::AppState;

/// The portal routes, and the school's routes for inviting guardians to it.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(account::me::me))
        .routes(routes!(account::me::overview))
        .routes(routes!(account::me::child))
        .routes(routes!(family::records::attendance))
        .routes(routes!(family::fees::fees))
        .routes(routes!(family::records::timetable))
        .routes(routes!(family::results::results))
        .routes(routes!(family::results::report_card))
        .routes(routes!(family::fees::receipt))
        .routes(routes!(account::notices::list))
        .routes(routes!(account::access::for_student))
        .routes(routes!(account::invite::invite))
        .routes(routes!(account::access::revoke))
}
