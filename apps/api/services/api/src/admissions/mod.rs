//! Applicants, leads and enrolment.
//!
//! An enquiry becomes an application, an offer for a place in a section, an accepted offer and
//! then a student. Enrolling is one transaction: the student, their guardian, the closed
//! application, both timelines and the `student.created` message are written together or not at all.

mod applicant;
pub mod input;
mod leads;
mod lists;
mod model;
mod policy;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use applicant::enroll::Enrolled;
pub use applicant::journey::Seats;
pub use applicant::write::Deleted;
pub use leads::{Lead, LeadList, LeadMatch, Matches, NextAction};
pub use lists::list::{ApplicantList, Column};
pub use model::{Applicant, ApplicantDetail, ApplicantEnvelope, Paper, Papers, Seat};

use crate::state::AppState;

/// The applicant and lead routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(lists::list::list, applicant::write::create))
        .routes(routes!(lists::list::board))
        .routes(routes!(applicant::write::remove_many))
        .routes(routes!(lists::list::one, applicant::write::update))
        .routes(routes!(applicant::journey::seats))
        .routes(routes!(applicant::journey::move_to))
        .routes(routes!(applicant::enroll::enroll))
        .routes(routes!(applicant::papers::add))
        .routes(routes!(applicant::papers::set, applicant::papers::remove))
        .routes(routes!(leads::list))
        .routes(routes!(leads::matches))
        .routes(routes!(leads::contact))
}
