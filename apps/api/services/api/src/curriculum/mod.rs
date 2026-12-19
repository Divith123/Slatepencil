//! Academic planning: the syllabus of a class in a subject, the versions of its plan and which
//! topics each section has been taught.

mod coverage;
pub mod input;
mod model;
mod policy;
mod syllabus;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use model::{
    ListedSyllabus, Syllabus, SyllabusCan, SyllabusCoverage, SyllabusDetail, SyllabusDraft,
    SyllabusEnvelope, SyllabusNamed, SyllabusProgress, SyllabusSectionProgress, SyllabusTopic,
    SyllabusVersion, SyllabusYear,
};
pub use syllabus::list::{SyllabusList, SyllabusToPlan, SyllabusYearChoice};
pub use syllabus::syllabi::SyllabusTopicList;

use crate::state::AppState;

/// The curriculum routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(syllabus::list::list, syllabus::syllabi::create))
        .routes(routes!(syllabus::syllabi::one, syllabus::syllabi::remove))
        .routes(routes!(coverage::mark))
        .routes(routes!(
            syllabus::plan::save_draft,
            syllabus::plan::discard_draft
        ))
        .routes(routes!(syllabus::plan::publish))
        .routes(routes!(syllabus::syllabi::version))
}
