//! The student register: who is at the institution, the details held on each of them, and the
//! adults responsible for them.
//!
//! Not yet served: `POST /v1/students/import` (it needs the bulk import runner).

mod guardians;
mod input;
mod list;
mod model;
mod update;
mod write;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use list::{StudentEnvelope, StudentList};
pub use model::{Guardian, Student, StudentSummary, YearOfStudy};
pub use write::{Removed, forget_records};

use crate::state::AppState;

/// The student routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list::list, write::create))
        .routes(routes!(write::remove_many))
        .routes(routes!(list::one, update::update))
        .routes(routes!(guardians::add))
        .routes(routes!(guardians::update, guardians::remove))
}
