//! The staff register: who works at the institution, whether they can sign in, and what happens
//! to their sign-in when they leave.
//!
//! A staff member who is marked as left, or whose record is deleted, loses their staff membership
//! in the same transaction (see `offboard.rs`); the owner and the person acting cannot be locked
//! out this way, and a refused change leaves the record as it was.

pub mod input;
mod joining;
mod list;
mod model;
mod policy;
mod record;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use joining::import::{ImportedBefore, RowProblem, StaffImportReport};
pub(crate) use joining::invites::issue as issue_invitation;
pub(crate) use joining::trial::rehearse;
pub use model::{StaffAccess, StaffEnvelope, StaffList, StaffMember, StaffRecord};
pub use record::offboard::StaffRemoved;
pub(crate) use record::security::record as record_security_event;
pub use record::write::StaffCreated;

use crate::state::AppState;

/// The staff routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list::list, record::write::create))
        .routes(routes!(record::offboard::remove_many))
        .routes(routes!(joining::import::import_rows))
        .routes(routes!(list::one, record::write::update))
        .routes(routes!(joining::invites::invite, joining::invites::cancel))
}
