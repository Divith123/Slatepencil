//! Homework: assignments for a class in a subject, and the register of what each learner has
//! handed in, had returned or been excused from.

pub mod input;
mod list;
mod marks;
mod model;
mod policy;
mod scope;
mod write;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use list::{HomeworkCounts, HomeworkList, HomeworkSubjectChoice, HomeworkSubjectChoices};
pub use model::{
    Homework, HomeworkCan, HomeworkDetail, HomeworkNamed, HomeworkSubmission, WorkProgress,
};
pub use write::HomeworkEnvelope;

use crate::state::AppState;

/// The homework routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list::list, write::create))
        .routes(routes!(list::counts))
        .routes(routes!(list::subjects))
        .routes(routes!(write::one, write::update, write::remove))
        .routes(routes!(marks::marks))
}
