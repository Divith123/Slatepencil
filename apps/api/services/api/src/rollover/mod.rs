//! Moving to the next academic year: the setup the screen offers, a preview of a plan, and carrying
//! the plan out. The plan says where each group of students (a class and section) goes and may set
//! aside single students who stay or leave. Carrying it out is one transaction: the year that runs
//! is completed (its exams' students written down first), the next becomes current, each student's
//! year is recorded and the students move, or nothing changes. Only those who run the institution
//! (`settings.workspace`) may do it.

mod apply;
mod commit;
pub mod input;
mod load;
mod read;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use commit::Committed;
pub use load::YearRef;
pub use read::{PreviewAnswer, Setup, SetupClass, SetupSection, SetupUnit};

use crate::state::AppState;

/// The rollover routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(read::setup, commit::handler))
        .routes(routes!(read::preview_plan))
}
