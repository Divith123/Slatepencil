//! The school calendar: its own entries, and everything else with a date, in one view.

mod entries;
mod input;
mod layers;
mod view;
mod year_entries;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use entries::{CalendarEntry, EntryEnvelope, EventEnvelope};
pub use view::{CalendarItem, CalendarRange, RangeYear};

use crate::state::AppState;

/// The calendar routes, and the year-addressed entry routes that share their writer.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(view::range))
        .routes(routes!(entries::create))
        .routes(routes!(entries::one, entries::update, entries::remove))
        .routes(routes!(year_entries::year_create))
        .routes(routes!(
            year_entries::year_update,
            year_entries::year_remove
        ))
}
