//! What a person can do to their own account: it is theirs alone, whichever institution they are
//! in. Their profile, their picture and the devices signed in as them.
//!
//! Signing a device out deletes its session row, which is what this API checks every request
//! against. The sign-in library also keeps a short-lived copy of a session in its own cache; this
//! API cannot clear that copy (see the migration report).

mod current;
mod devices;
pub mod input;
mod picture;
mod read;

use axum::extract::DefaultBodyLimit;
use utoipa_axum::{router::OpenApiRouter, routes};

pub use devices::{DeviceList, SignedInDevice, SignedOut, SignedOutOthers};
pub use picture::{PictureRemoved, PictureSet};
pub use read::OwnProfile;

use crate::state::AppState;

/// The profile routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(read::profile))
        .routes(routes!(devices::list))
        .routes(routes!(devices::sign_out))
        .routes(routes!(devices::sign_out_others))
        .merge(
            OpenApiRouter::new()
                .routes(routes!(picture::remove, picture::set))
                .layer(DefaultBodyLimit::max(PICTURE_BODY_LIMIT)),
        )
}

/// The most bytes a picture request may carry: the data URL may take 2,000,000 characters and the
/// JSON around it a few more.
pub const PICTURE_BODY_LIMIT: usize = input::DATA_URL_MAX + 1024;
