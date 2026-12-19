//! The log of changes to who can get into an institution. Other modules write to it
//! ([`record`]); this one reads it.

mod events;
mod policy;
mod record;
mod zone;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use events::{SecurityEntry, SecurityEvents};
pub use record::{Event, record};
pub(crate) use zone::{LOCAL_DATE, LOCAL_TIME, ZONE, local};

use crate::state::AppState;

/// The security routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(events::list))
}
