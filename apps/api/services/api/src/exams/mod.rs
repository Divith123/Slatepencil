//! Exams, papers and marks: setting an exam up for each group, entering marks, working out results,
//! publishing them to the families and keeping a trail of every correction.

mod input;
mod list;
mod model;
mod planning;
mod policy;
mod results;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use list::{
    ExamEnvelope, ExamList, ExamScales, ExamSubject, ExamSubjects, ExamTerm, ExamYear, ExamYears,
};
pub(crate) use model::SITS;
pub use model::{Exam, ExamDetail, ExamPaper, ExamProgress, ExamSitter};
pub use planning::change::ExamsDeleted;
pub use planning::setup::ExamsMade;
pub use results::marks::{MarksSaved, MarksSheet, MarksStudent};
pub(crate) use results::sheet::{Only, published_results_of, published_sheets};

pub use input::judged;

use crate::state::AppState;

/// The exam routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list::list, planning::setup::create))
        .routes(routes!(list::years))
        .routes(routes!(list::scales))
        .routes(routes!(list::subjects))
        .routes(routes!(planning::change::remove_many))
        .routes(routes!(list::one, planning::change::update))
        .routes(routes!(planning::papers::add))
        .routes(routes!(planning::papers::update))
        .routes(routes!(planning::papers::remove))
        .routes(routes!(results::marks::sheet, results::marks::save))
        .routes(routes!(results::sheet::results))
        .routes(routes!(results::publish::publish))
        .routes(routes!(results::publish::unpublish))
}
