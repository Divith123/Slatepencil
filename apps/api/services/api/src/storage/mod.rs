//! Files and pictures: where they are kept, and the upload of an image.
//!
//! Files are scanned for what they claim to be, bounded, kept under a key that names the
//! institution and the record, and never public: a record's file is read back through the API,
//! after the caller's rights to that record are checked. Only logos and profile pictures have a
//! public address, as in the legacy.

mod failure;
pub mod input;
mod objects;
mod upload;

use axum::extract::DefaultBodyLimit;
use utoipa_axum::{router::OpenApiRouter, routes};

pub use failure::Failure;
pub use objects::{Boxed, MemoryStore, ObjectStore, Objects, StoreError, Stored, Unconfigured};
pub use upload::{UPLOAD_BODY_LIMIT, Uploaded};

use crate::state::AppState;

/// The storage routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(upload::upload))
        .layer(DefaultBodyLimit::max(UPLOAD_BODY_LIMIT))
}
