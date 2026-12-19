//! The decision every route makes before it touches data.
//!
//! Mirrors the legacy `AccessService` and `request-context`: a request is allowed when the caller
//! is signed in, belongs to the institution the tab shows, and holds a role with the permission.
//! Tenant, actor and role come from the verified session and the membership row, never from the
//! request body or a client-supplied id.

use crate::roles::{can, find_role, is_portal_role};

/// Where a person stands in the institution they are working in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Membership {
    /// `workspace_member.id`.
    pub id: String,
    /// The institution.
    pub workspace_id: String,
    /// The role id.
    pub role: String,
}

/// Why a request is refused. Each maps to one HTTP status and a stable code.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Denied {
    /// No valid session: 401.
    #[error("Sign in to continue.")]
    SignedOut,
    /// Signed in but belongs to no institution yet: 404.
    #[error("Finish setting up your workspace first.")]
    NoWorkspace,
    /// The tab shows another institution than the account works in now: 409.
    #[error("This account is now working in another institution. Reload to continue.")]
    WorkspaceChanged,
    /// The role cannot do this: 403.
    #[error("Your role ({role}) cannot do that.")]
    Forbidden {
        /// The role's label.
        role: String,
    },
    /// The route is for staff and the caller is a parent: 403.
    #[error("That is for the {{institution}}'s staff.")]
    StaffOnly,
}

/// The institution a tab says it is showing, from the `x-workspace-id` header; anything that is
/// not a plausible id (`[A-Za-z0-9_-]{8,64}`) is ignored.
///
/// ```
/// use authz::policy::workspace_from_header;
///
/// assert_eq!(workspace_from_header(Some("w-12345678")).as_deref(), Some("w-12345678"));
/// assert_eq!(workspace_from_header(Some("short")), None);
/// assert_eq!(workspace_from_header(Some("has space in it")), None);
/// assert_eq!(workspace_from_header(None), None);
/// ```
#[must_use]
pub fn workspace_from_header(value: Option<&str>) -> Option<String> {
    let raw = value?;
    let ok = (8..=64).contains(&raw.len())
        && raw
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    ok.then(|| raw.to_owned())
}

/// Refuses a request from a tab that shows a different institution from the one the account works
/// in, rather than letting its edit land in the wrong place.
///
/// # Errors
///
/// [`Denied::WorkspaceChanged`] when both are known and differ.
pub fn assert_showing(membership: Option<&Membership>, shown: Option<&str>) -> Result<(), Denied> {
    match (membership, shown) {
        (Some(m), Some(shown)) if m.workspace_id != shown => Err(Denied::WorkspaceChanged),
        _ => Ok(()),
    }
}

/// The membership the caller works under, or why there is none.
///
/// # Errors
///
/// [`Denied::NoWorkspace`] without a membership, [`Denied::WorkspaceChanged`] for a stale tab.
pub fn member<'a>(
    membership: Option<&'a Membership>,
    shown: Option<&str>,
) -> Result<&'a Membership, Denied> {
    assert_showing(membership, shown)?;
    membership.ok_or(Denied::NoWorkspace)
}

/// Like [`member`], and refuses unless the role holds at least one of the permissions.
///
/// # Errors
///
/// [`Denied::Forbidden`] naming the role.
pub fn permitted<'a>(
    membership: Option<&'a Membership>,
    shown: Option<&str>,
    any_of: &[&str],
) -> Result<&'a Membership, Denied> {
    let found = member(membership, shown)?;
    if any_of.iter().any(|permission| can(&found.role, permission)) {
        Ok(found)
    } else {
        Err(Denied::Forbidden {
            role: find_role(&found.role).map_or_else(|| found.role.clone(), |r| r.label.to_owned()),
        })
    }
}

/// Like [`member`], for screens that belong to the school's staff: a parent in the portal is turned
/// away.
///
/// # Errors
///
/// [`Denied::StaffOnly`] for the portal role.
pub fn staff<'a>(
    membership: Option<&'a Membership>,
    shown: Option<&str>,
) -> Result<&'a Membership, Denied> {
    let found = member(membership, shown)?;
    if is_portal_role(&found.role) {
        Err(Denied::StaffOnly)
    } else {
        Ok(found)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn membership(role: &str) -> Membership {
        Membership {
            id: "m1".into(),
            workspace_id: "w-12345678".into(),
            role: role.into(),
        }
    }

    #[test]
    fn no_membership_is_not_found_not_forbidden() {
        assert_eq!(member(None, None), Err(Denied::NoWorkspace));
    }

    #[test]
    fn a_stale_tab_is_told_to_reload_before_anything_else() {
        let m = membership("owner");
        assert_eq!(
            member(Some(&m), Some("w-87654321")),
            Err(Denied::WorkspaceChanged)
        );
        assert_eq!(
            member(Some(&m), Some("w-12345678")).map(|x| x.id.as_str()),
            Ok("m1")
        );
        assert_eq!(member(Some(&m), None).map(|x| x.id.as_str()), Ok("m1"));
        assert_eq!(member(None, Some("w-87654321")), Err(Denied::NoWorkspace));
    }

    #[test]
    fn permission_checks_name_the_role_in_words() {
        let m = membership("teacher");
        assert_eq!(
            permitted(Some(&m), None, &["fees.view"]),
            Err(Denied::Forbidden {
                role: "Teacher".into()
            })
        );
        assert!(permitted(Some(&m), None, &["fees.view", "attendance.edit"]).is_ok());
        assert_eq!(
            permitted(Some(&membership("ghost")), None, &["students.view"]),
            Err(Denied::Forbidden {
                role: "ghost".into()
            })
        );
    }

    #[test]
    fn a_route_that_names_no_permission_allows_nobody() {
        assert!(permitted(Some(&membership("owner")), None, &[]).is_err());
    }

    #[test]
    fn parents_are_turned_away_from_staff_screens() {
        assert_eq!(
            staff(Some(&membership("guardian")), None),
            Err(Denied::StaffOnly)
        );
        assert!(staff(Some(&membership("staff")), None).is_ok());
    }
}
