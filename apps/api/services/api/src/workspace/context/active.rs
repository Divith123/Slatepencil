//! The institution a person is working in right now, for routes that are open to someone who has
//! none yet (the legacy `activeMembership`).

use authz::policy::{self, Membership};
use axum::{
    extract::FromRequestParts,
    http::{HeaderMap, request::Parts},
};

use crate::{
    error::AppError,
    extract::access::{SessionUser, session_user},
    state::AppState,
};

/// A signed-in person and the institution they work in, if they have one. A tab that shows another
/// institution than the account works in now is refused with 409, as everywhere else.
#[derive(Debug, Clone)]
pub struct Active {
    /// The signed-in person.
    pub user: SessionUser,
    /// Their membership in the institution they used last.
    pub membership: Option<Membership>,
}

/// The institution an account works in: the one it used last. The tab's claim about which
/// institution it shows is checked against it.
///
/// # Errors
///
/// 409 when the tab shows another institution than the account works in now.
pub async fn membership_of(
    state: &AppState,
    headers: &HeaderMap,
    user_id: &str,
) -> Result<Option<Membership>, AppError> {
    let row: Option<(String, String, String)> = sqlx::query_as(
        "select id, workspace_id, role from workspace_member
          where user_id = $1 order by last_active_at desc, created_at asc limit 1",
    )
    .bind(user_id)
    .fetch_optional(&state.pool)
    .await?;
    let membership = row.map(|(id, workspace_id, role)| Membership {
        id,
        workspace_id,
        role,
    });
    let shown =
        policy::workspace_from_header(headers.get("x-workspace-id").and_then(|v| v.to_str().ok()));
    policy::assert_showing(membership.as_ref(), shown.as_deref())?;
    Ok(membership)
}

impl Active {
    /// The institution, or why the person has none.
    ///
    /// # Errors
    ///
    /// 404 without an institution.
    pub fn workspace(&self) -> Result<&Membership, AppError> {
        self.membership
            .as_ref()
            .ok_or_else(|| policy::Denied::NoWorkspace.into())
    }

    /// Turns a parent in the portal away (`@StaffUser()`).
    ///
    /// # Errors
    ///
    /// 403 for a parent.
    pub fn staff_only(&self) -> Result<(), AppError> {
        match &self.membership {
            Some(m) if authz::roles::is_portal_role(&m.role) => {
                Err(policy::Denied::StaffOnly.into())
            }
            _ => Ok(()),
        }
    }
}

impl FromRequestParts<AppState> for Active {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user = session_user(state, parts).await?;
        let membership = membership_of(state, &parts.headers, &user.id).await?;
        Ok(Self { user, membership })
    }
}
