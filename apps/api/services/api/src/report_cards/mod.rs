//! Report cards: a group's cards worked out from its published exams, the remarks written on them,
//! and sharing them with the families, with a trail of every remark changed.

mod building;
mod input;
mod model;
mod policy;
mod sharing;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use building::card_types::{
    CardOutcome, CardStudent, CardYear, ReportCard, ReportCardAttendance,
};
pub use building::cards::ReportCardList;
pub(crate) use building::cards::card_of;
pub use building::overview::{OverviewExam, OverviewStudent, ReportCardsOverview};
pub use input::judged;
pub use model::{ReportCardReleased, ReportCardRemarks, ReportCardTerm, ReportCardYear};
pub use sharing::release::CardsReleased;

use crate::state::AppState;

/// The report-card routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(building::overview::overview))
        .routes(routes!(building::cards::cards))
        .routes(routes!(sharing::release::release))
        .routes(routes!(sharing::release::unrelease))
        .routes(routes!(building::cards::card))
        .routes(routes!(sharing::remarks::remarks))
}
