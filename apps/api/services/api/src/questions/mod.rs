//! The question bank: questions written as drafts, reviewed and approved by a second person, the
//! blueprints papers are drawn by, and the papers drawn from them.

mod bank;
mod blueprint;
mod input;
mod model;
mod papers;
mod policy;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use bank::detail::{QuestionDetail, QuestionEnvelope, QuestionEvent, QuestionUse};
pub use bank::draft::DraftDiscarded;
pub use bank::list::{
    BankCounts, LatestVersion, QuestionList, QuestionSummary, QuestionTag, QuestionTags,
};
pub use blueprint::blueprints::{Blueprint, BlueprintEnvelope, BlueprintList, BlueprintRuleView};
pub use input::judged;
pub(crate) use model::ISO;
pub use model::{QuestionChoice, QuestionVersion};
pub use papers::drawn::{
    ExamPaperChoice, ExamPaperChoices, PaperDraw, PaperDrawEnvelope, PaperDrawList,
    PaperDrawSummary, PaperExamLink, PaperQuestion,
};
pub use papers::letterhead::PaperLetterhead;
pub(crate) use papers::letterhead::letterhead_of;

use crate::state::AppState;

/// The question-bank routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(bank::list::list, bank::draft::create))
        .routes(routes!(bank::list::tags))
        .routes(routes!(bank::detail::get, bank::draft::remove))
        .routes(routes!(bank::draft::save_draft, bank::draft::discard_draft))
        .routes(routes!(bank::review::submit))
        .routes(routes!(bank::review::approve))
        .routes(routes!(bank::review::return_to_draft))
        .routes(routes!(bank::review::retire))
        .routes(routes!(bank::review::reinstate))
        .routes(routes!(
            blueprint::blueprints::list,
            blueprint::blueprint_write::create
        ))
        .routes(routes!(papers::draws::list_all))
        .routes(routes!(papers::draws::paper))
        .routes(routes!(
            blueprint::blueprints::get,
            blueprint::blueprint_write::update,
            blueprint::blueprint_write::remove
        ))
        .routes(routes!(papers::draws::list_for, papers::draws::draw))
        .routes(routes!(papers::draws::exam_papers))
        .routes(routes!(blueprint::blueprint_write::copy))
        .routes(routes!(blueprint::blueprint_write::approve))
        .routes(routes!(blueprint::blueprint_write::retire))
}
