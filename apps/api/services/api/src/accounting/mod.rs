//! Accounting: the period's figures, its balanced double-entry journal and the log of refunds, voids
//! and concessions, all read out of the fee ledger and the posted pay runs. Nothing is stored, so a
//! figure can never disagree with the receipt it came from. `accounting.view` reads.

mod adjustments;
pub(crate) mod events;
pub mod input;
mod journal;
mod policy;
mod summary;
mod whole;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use adjustments::{Adjustment, Adjustments};
pub use journal::{Entry, JournalPage, Line};
pub use policy::AccountingView;
pub use summary::{Received, Summary};
pub(crate) use whole::all_events;

use crate::state::AppState;

/// The accounting routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(summary::handler))
        .routes(routes!(journal::page))
        .routes(routes!(journal::csv))
        .routes(routes!(adjustments::handler))
}
