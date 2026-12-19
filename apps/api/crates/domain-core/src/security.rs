//! What the API and the web app agree on for the security log, and the password limits.
//!
//! ```
//! use domain_core::security::{SecurityEventKind, PASSWORD_MIN_LENGTH};
//!
//! assert_eq!(SecurityEventKind::ALL.len(), 7);
//! assert_eq!(SecurityEventKind::MemberJoined.as_str(), "member.joined");
//! assert_eq!("member.removed".parse::<SecurityEventKind>(), Ok(SecurityEventKind::MemberRemoved));
//! assert!(PASSWORD_MIN_LENGTH < 128);
//! ```

use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// The most entries one security-log request returns. Older entries stay in the database.
pub const SECURITY_LOG_LIMIT: usize = 50;
/// How short a password may be. Forms say it first; the API enforces it at sign-up and reset.
pub const PASSWORD_MIN_LENGTH: usize = 10;
/// How long a password may be.
pub const PASSWORD_MAX_LENGTH: usize = 128;

/// The kinds of change the log records, in the order the filters list them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SecurityEventKind {
    /// Someone joined the institution.
    #[serde(rename = "member.joined")]
    MemberJoined,
    /// A member's role changed.
    #[serde(rename = "member.role-changed")]
    MemberRoleChanged,
    /// A member was removed.
    #[serde(rename = "member.removed")]
    MemberRemoved,
    /// An invitation was sent.
    #[serde(rename = "invitation.sent")]
    InvitationSent,
    /// An invitation was sent again.
    #[serde(rename = "invitation.resent")]
    InvitationResent,
    /// An invitation was withdrawn.
    #[serde(rename = "invitation.withdrawn")]
    InvitationWithdrawn,
    /// A parent's portal access was removed.
    #[serde(rename = "portal.access-removed")]
    PortalAccessRemoved,
}

impl SecurityEventKind {
    /// Every kind, in the order the filters list them.
    pub const ALL: [Self; 7] = [
        Self::MemberJoined,
        Self::MemberRoleChanged,
        Self::MemberRemoved,
        Self::InvitationSent,
        Self::InvitationResent,
        Self::InvitationWithdrawn,
        Self::PortalAccessRemoved,
    ];

    /// The wire and database form, such as `member.role-changed`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MemberJoined => "member.joined",
            Self::MemberRoleChanged => "member.role-changed",
            Self::MemberRemoved => "member.removed",
            Self::InvitationSent => "invitation.sent",
            Self::InvitationResent => "invitation.resent",
            Self::InvitationWithdrawn => "invitation.withdrawn",
            Self::PortalAccessRemoved => "portal.access-removed",
        }
    }
}

impl FromStr for SecurityEventKind {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.as_str() == text)
            .ok_or(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_round_trips_through_its_text_and_serde() {
        for kind in SecurityEventKind::ALL {
            assert_eq!(kind.as_str().parse::<SecurityEventKind>(), Ok(kind));
            let json = serde_json::to_string(&kind).unwrap();
            assert_eq!(json, format!("\"{}\"", kind.as_str()));
            assert_eq!(
                serde_json::from_str::<SecurityEventKind>(&json).unwrap(),
                kind
            );
        }
    }

    #[test]
    fn unknown_text_is_not_a_kind() {
        assert_eq!("member.exploded".parse::<SecurityEventKind>(), Err(()));
    }

    #[test]
    fn limits_match_the_legacy() {
        let policy: serde_json::Value =
            serde_json::from_str(include_str!("password-policy.json")).unwrap();
        assert_eq!(SECURITY_LOG_LIMIT, 50);
        assert_eq!(policy["minLength"], PASSWORD_MIN_LENGTH);
        assert_eq!(policy["maxLength"], PASSWORD_MAX_LENGTH);
    }
}
