//! The caller of a route the legacy marked `@StaffUser()`.

use axum::{extract::FromRequestParts, http::request::Parts};

use crate::{error::AppError, state::AppState, workspace::Active};

/// A signed-in account that is not a parent in the portal, with or without an institution, and the
/// institution it works in if it has one.
///
/// The legacy guard looked the account's institution up the way every other guard did, so a tab
/// that shows another institution than the account works in now was refused with 409 here too
/// (before the portal check); [`Active`] does the same, which the plain `StaffUser` extractor does
/// not.
#[derive(Debug, Clone)]
pub struct Staffer(pub Active);

impl std::ops::Deref for Staffer {
    type Target = Active;

    fn deref(&self) -> &Active {
        &self.0
    }
}

impl FromRequestParts<AppState> for Staffer {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let active = Active::from_request_parts(parts, state).await?;
        active.staff_only()?;
        Ok(Self(active))
    }
}
