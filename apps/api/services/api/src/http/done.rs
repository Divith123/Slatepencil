//! The answer to a request that has nothing to return.

use serde::Serialize;
use utoipa::ToSchema;

/// `{"status":"ok"}`.
#[derive(Debug, Serialize, ToSchema)]
pub struct Done {
    /// Always `ok`.
    pub status: &'static str,
}

impl Done {
    /// The usual answer.
    #[must_use]
    pub const fn ok() -> Self {
        Self { status: "ok" }
    }
}
