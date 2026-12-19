//! Scholarships and concessions: the schemes an institution offers, students' applications to them,
//! a second person's approval, and what an approved award takes off the student's fee lines.
//!
//! `scholarships.view` reads; `scholarships.edit` offers schemes and raises applications;
//! `scholarships.delete` decides them, takes awards back and closes or removes schemes. Whoever raised
//! an application can never be the one to decide it.

pub(crate) mod awarding;
mod awards;
pub mod input;
mod model;
mod offer;
mod policy;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use awarding::outcome::{AwardOutcome, Skipped};
pub use awards::{Award, AwardCounts, AwardDetail, AwardEnvelope, AwardList, AwardStudent};
pub use model::{Adjustment, Scheme};
pub use offer::schemes::{SchemeEnvelope, SchemeList};
pub use policy::{ScholarshipsDelete, ScholarshipsEdit, ScholarshipsView};

use crate::state::AppState;

/// The scholarship routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(offer::schemes::list, offer::schemes::create))
        .routes(routes!(
            offer::schemes::one,
            offer::schemes::update,
            offer::schemes::remove
        ))
        .routes(routes!(offer::schemes::close))
        .routes(routes!(offer::schemes::reopen))
        .routes(routes!(awards::list, awarding::raise::raise))
        .routes(routes!(awards::one))
        .routes(routes!(awarding::decide::decide))
        .routes(routes!(awarding::take_back::revoke))
        .routes(routes!(awarding::take_back::sync))
}
