//! Whether a guardian may be invited to the portal and where they stand with it.

/// Where a guardian stands with the portal, from the school's side.
///
/// ```
/// use domain_institution::portal::portal_status;
///
/// assert_eq!(portal_status(true, None, 100), "active");
/// assert_eq!(portal_status(false, Some(200), 100), "invited");
/// assert_eq!(portal_status(false, Some(100), 100), "expired");
/// assert_eq!(portal_status(false, None, 100), "none");
/// ```
#[must_use]
pub const fn portal_status(
    has_access: bool,
    invitation_expires_ms: Option<i64>,
    now_ms: i64,
) -> &'static str {
    if has_access {
        return "active";
    }
    match invitation_expires_ms {
        None => "none",
        Some(expires) if expires > now_ms => "invited",
        Some(_) => "expired",
    }
}

/// What is already known about an address before a portal invitation goes out to it.
#[derive(Debug, Clone, Copy)]
pub struct InviteContext {
    /// Whether the guardian has an address at all.
    pub has_email: bool,
    /// Whether an account with this address belongs to this school: `Some(true)` as a parent,
    /// `Some(false)` as part of the team.
    pub membership_is_portal: Option<bool>,
    /// Whether a pending invitation to this school for the address is a parent's.
    pub invitation_is_portal: Option<bool>,
}

/// Why a portal invitation must not be sent to the address, or `None` when it may be.
///
/// ```
/// use domain_institution::portal::{InviteContext, invite_block};
///
/// let fresh = InviteContext { has_email: true, membership_is_portal: None, invitation_is_portal: None };
/// assert_eq!(invite_block(&fresh), None);
/// assert_eq!(invite_block(&InviteContext { has_email: false, ..fresh }), Some("Add an email address first."));
/// assert_eq!(invite_block(&InviteContext { membership_is_portal: Some(true), ..fresh }), Some("Already has access."));
/// ```
#[must_use]
pub fn invite_block(context: &InviteContext) -> Option<&'static str> {
    if !context.has_email {
        return Some("Add an email address first.");
    }
    if let Some(is_portal) = context.membership_is_portal {
        return Some(if is_portal {
            "Already has access."
        } else {
            "That address belongs to someone on the {institution}'s team."
        });
    }
    match context.invitation_is_portal {
        Some(false) => Some("That address has been invited to join the {institution}'s team."),
        _ => None,
    }
}
