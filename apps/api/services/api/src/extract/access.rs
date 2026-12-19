//! Who is asking, in which institution, and whether they may.
//!
//! [`Permitted<P>`] is the only way a handler learns the workspace it works in. Using it makes the
//! route private: a handler without it is public, and the route inventory test in `tests/` fails
//! when a route is public without being listed as such.

use std::marker::PhantomData;

use api_contract::ApiError;
use authz::{cookie::session_token, policy};
use axum::{extract::FromRequestParts, http::request::Parts};
use sqlx::PgPool;

use crate::{error::AppError, state::AppState};

/// The signed-in person.
#[derive(Debug, Clone)]
pub struct SessionUser {
    /// `user.id`.
    pub id: String,
    /// Their name, copied onto the rows they create.
    pub name: String,
}

/// The caller, the institution they work in and the role they hold there.
#[derive(Debug, Clone)]
pub struct Access {
    /// The signed-in person.
    pub user: SessionUser,
    /// The workspace every query is scoped to.
    pub workspace_id: String,
    /// The caller's membership in it.
    pub member_id: String,
    /// The role they hold there.
    pub role: String,
}

/// A route's permission: the caller's role must hold at least one of `ANY_OF`.
pub trait Policy: Send + Sync + 'static {
    /// Permissions of the form `module.action`, any one of which suffices.
    const ANY_OF: &'static [&'static str];
}

/// [`Access`] that has been checked against the policy `P`.
#[derive(Debug, Clone)]
pub struct Permitted<P>(pub Access, PhantomData<P>);

/// The user behind a session token, if the session is live.
///
/// better-auth stores `expires_at` as a timestamp without a zone, in UTC.
async fn user_of_session(pool: &PgPool, token: &str) -> Result<Option<SessionUser>, sqlx::Error> {
    let row: Option<(String, String)> = sqlx::query_as(
        "select u.id, u.name
           from session s join \"user\" u on u.id = s.user_id
          where s.token = $1 and s.expires_at > (now() at time zone 'utc')",
    )
    .bind(token)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|(id, name)| SessionUser { id, name }))
}

/// The institution a person works in: the one they used last.
async fn last_used_membership(
    pool: &PgPool,
    user_id: &str,
) -> Result<Option<policy::Membership>, sqlx::Error> {
    let row: Option<(String, String, String)> = sqlx::query_as(
        "select id, workspace_id, role from workspace_member
          where user_id = $1 order by last_active_at desc, created_at asc limit 1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|(id, workspace_id, role)| policy::Membership {
        id,
        workspace_id,
        role,
    }))
}

/// The person behind the request's session cookie.
///
/// # Errors
///
/// 401 without a live session.
pub async fn session_user(state: &AppState, parts: &Parts) -> Result<SessionUser, AppError> {
    let cookie = parts
        .headers
        .get(axum::http::header::COOKIE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    let token = session_token(cookie, &state.auth_secret, state.secure_cookies)
        .ok_or(policy::Denied::SignedOut)?;
    Ok(user_of_session(&state.pool, &token)
        .await?
        .ok_or(policy::Denied::SignedOut)?)
}

/// The institution a person works in and the tab's claim about it.
pub(super) async fn membership_of(
    state: &AppState,
    parts: &Parts,
    user: &SessionUser,
) -> Result<(Option<policy::Membership>, Option<String>), AppError> {
    let membership = last_used_membership(&state.pool, &user.id).await?;
    let shown = policy::workspace_from_header(
        parts
            .headers
            .get("x-workspace-id")
            .and_then(|v| v.to_str().ok()),
    );
    Ok((membership, shown))
}

fn access_of(user: SessionUser, found: &policy::Membership) -> Access {
    Access {
        user,
        workspace_id: found.workspace_id.clone(),
        member_id: found.id.clone(),
        role: found.role.clone(),
    }
}

/// Resolves a request's caller. Exposed for tests; routes use [`Permitted`].
///
/// # Errors
///
/// 401 without a live session, 404 without a membership, 409 for a stale tab, 403 for a role that
/// holds none of `any_of`.
pub async fn resolve(state: &AppState, parts: &Parts, any_of: &[&str]) -> Result<Access, AppError> {
    let user = session_user(state, parts).await?;
    let (membership, shown) = membership_of(state, parts, &user).await?;
    let found = policy::permitted(membership.as_ref(), shown.as_deref(), any_of)?;
    Ok(access_of(user, found))
}

/// A member of the institution they are working in, whatever their role (`@Member()`).
///
/// # Errors
///
/// 401 signed out, 404 without an institution, 409 for a stale tab.
pub async fn resolve_member(state: &AppState, parts: &Parts) -> Result<Access, AppError> {
    let user = session_user(state, parts).await?;
    let (membership, shown) = membership_of(state, parts, &user).await?;
    let found = policy::member(membership.as_ref(), shown.as_deref())?;
    Ok(access_of(user, found))
}

/// A member who is not a parent in the portal (`@Staff()`).
///
/// # Errors
///
/// As [`resolve_member`], and 403 for a parent.
pub async fn resolve_staff(state: &AppState, parts: &Parts) -> Result<Access, AppError> {
    let user = session_user(state, parts).await?;
    let (membership, shown) = membership_of(state, parts, &user).await?;
    let found = policy::staff(membership.as_ref(), shown.as_deref())?;
    Ok(access_of(user, found))
}

/// A signed-in account that is not a parent, with or without an institution (`@StaffUser()`).
///
/// # Errors
///
/// 401 signed out, 403 for a parent in the portal.
pub async fn resolve_staff_user(state: &AppState, parts: &Parts) -> Result<SessionUser, AppError> {
    let user = session_user(state, parts).await?;
    let membership = last_used_membership(&state.pool, &user.id).await?;
    if membership
        .as_ref()
        .is_some_and(|m| authz::roles::is_portal_role(&m.role))
    {
        return Err(policy::Denied::StaffOnly.into());
    }
    Ok(user)
}

impl<P: Policy> FromRequestParts<AppState> for Permitted<P> {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        // A route that names no permission would allow nobody; refuse to build one by mistake.
        if P::ANY_OF.is_empty()
            || !P::ANY_OF
                .iter()
                .all(|p| authz::roles::is_known_permission(p))
        {
            tracing::error!(
                policy = std::any::type_name::<P>(),
                "route policy names an unknown permission"
            );
            return Err(AppError(ApiError::Internal));
        }
        Ok(Self(resolve(state, parts, P::ANY_OF).await?, PhantomData))
    }
}

impl<P> std::ops::Deref for Permitted<P> {
    type Target = Access;

    fn deref(&self) -> &Access {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug)]
    struct Nothing;
    impl Policy for Nothing {
        const ANY_OF: &'static [&'static str] = &[];
    }
    #[derive(Debug)]
    struct Misspelled;
    impl Policy for Misspelled {
        const ANY_OF: &'static [&'static str] = &["fees.edti"];
    }

    #[tokio::test]
    async fn a_route_whose_policy_allows_nobody_or_names_nothing_real_is_refused_before_any_lookup()
    {
        // A lazy pool never connects: reaching the database here would be a failure of the guard.
        let pool = PgPool::connect_lazy("postgres://nobody@127.0.0.1:1/none").unwrap();
        let state = AppState::new(pool, "x", false);
        let (mut parts, ()) = http::Request::builder().body(()).unwrap().into_parts();
        let empty = Permitted::<Nothing>::from_request_parts(&mut parts, &state)
            .await
            .unwrap_err();
        let typo = Permitted::<Misspelled>::from_request_parts(&mut parts, &state)
            .await
            .unwrap_err();
        assert_eq!((empty.0.status(), typo.0.status()), (500, 500));
    }
}
