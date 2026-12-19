//! Academic years and their terms.

mod closure;
pub mod input;
mod model;
mod periods;
mod read;
mod years;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use model::{ActivePeriod, CalendarEvent, Counts, Period, Year, YearDetail, YearEvent};
pub use periods::PeriodEnvelope;
pub use read::{YearDetailEnvelope, YearList};
pub use years::YearEnvelope;
pub(crate) use years::freeze_exams;

use crate::state::AppState;

/// The academic-year routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(read::list, years::create))
        .routes(routes!(read::suggestion))
        .routes(routes!(read::detail, years::update))
        .routes(routes!(years::make_current))
        .routes(routes!(closure::closure_checks))
        .routes(routes!(closure::close))
        .routes(routes!(closure::reopen))
        .routes(routes!(closure::archive))
        .routes(routes!(closure::restore))
        .routes(routes!(periods::create))
        .routes(routes!(periods::update, periods::remove))
}
