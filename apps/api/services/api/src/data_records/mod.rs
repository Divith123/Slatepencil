//! Downloading an institution's records and proving a download could be brought back.
//!
//! Everything here is for the people who run the institution (`settings.workspace`), and each list
//! also asks for the permission of its own module. A download is read from one moment of the
//! database, fingerprinted, and logged in the transaction that read it.

mod context;
mod dataset;
mod datasets;
mod input;
mod transfer;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use context::Context;
pub use dataset::{ALL, Dataset, IDS};
pub use domain_institution::exports::{Cell, MAX_EXPORT_ROWS, canonical_export, import_row_of};
pub use input::dataset_param;
pub use transfer::exports::{Catalogue, CatalogueEntry, ExportLog, ExportLogEntry, ExportPayload};
pub use transfer::imports::{ImportLog, ImportLogEntry};
pub use transfer::restore::{Finding, RestoreCheck, RestoreChecks};

use crate::state::AppState;

/// The data-records routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(transfer::exports::datasets))
        .routes(routes!(transfer::exports::history))
        .routes(routes!(transfer::exports::export))
        .routes(routes!(transfer::imports::history))
        .routes(routes!(transfer::restore::latest_checks))
        .routes(routes!(transfer::restore::check))
}
