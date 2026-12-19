//! Offline sync for the mobile app.
//!
//! The device holds a bounded, encrypted cache and a queue of intents; this module is the server's
//! half. `bootstrap` says what a device may hold, `changes` what happened since (tombstones
//! included), `operations` applies the queued intents under the server's own rules, and the push
//! token routes let the server nudge a device. Every answer is scoped by the verified session.

mod cursor;
mod devices;
mod operations;
mod snapshots;
mod views;

pub use devices::PushRegistration;
pub use operations::{Batch, Operation, Receipt, Receipts};
use utoipa_axum::{router::OpenApiRouter, routes};
pub use views::{Bootstrap, Changes, SyncChange, SyncItem};

use crate::state::AppState;

/// The sync routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(views::bootstrap))
        .routes(routes!(views::changes))
        .routes(routes!(operations::submit))
        .routes(routes!(operations::receipt))
        .routes(routes!(devices::register))
        .routes(routes!(devices::revoke))
}
