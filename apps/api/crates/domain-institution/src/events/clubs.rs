//! Clubs and their members.

use domain_core::text::collapse_spaces;

use super::error::EventError;

/// The longest club name, in UTF-16 units.
pub const CLUB_NAME_MAX: usize = 80;
/// The longest line about when a club meets, in UTF-16 units.
pub const MEETS_MAX: usize = 120;
/// What a member of a club may be.
pub const CLUB_ROLES: [&str; 3] = ["member", "captain", "secretary"];

/// A club's name, tidied and checked.
///
/// ```
/// use domain_institution::events::check_club_name;
///
/// assert_eq!(check_club_name("  Chess   club ").as_deref(), Ok("Chess club"));
/// assert!(check_club_name("   ").is_err());
/// assert!(check_club_name(&"x".repeat(81)).is_err());
/// ```
///
/// # Errors
///
/// [`EventError::ClubNameMissing`] for no name, [`EventError::TextTooLong`] for one over the limit.
pub fn check_club_name(raw: &str) -> Result<String, EventError> {
    let name = collapse_spaces(raw);
    if name.is_empty() {
        return Err(EventError::ClubNameMissing);
    }
    if name.encode_utf16().count() > CLUB_NAME_MAX {
        return Err(EventError::TextTooLong {
            what: "name",
            max: CLUB_NAME_MAX,
        });
    }
    Ok(name)
}

/// The line about when a club meets, tidied and checked.
///
/// ```
/// use domain_institution::events::check_meets;
///
/// assert_eq!(check_meets(" Fridays,  4pm ").as_deref(), Ok("Fridays, 4pm"));
/// assert!(check_meets(&"x".repeat(121)).is_err());
/// ```
///
/// # Errors
///
/// [`EventError::TextTooLong`] for a line over the limit.
pub fn check_meets(raw: &str) -> Result<String, EventError> {
    let line = collapse_spaces(raw);
    if line.encode_utf16().count() > MEETS_MAX {
        return Err(EventError::TextTooLong {
            what: "meeting time",
            max: MEETS_MAX,
        });
    }
    Ok(line)
}

/// A member's role, which must be one of [`CLUB_ROLES`].
///
/// ```
/// use domain_institution::events::check_club_role;
///
/// assert_eq!(check_club_role("captain"), Ok("captain"));
/// assert!(check_club_role("president").is_err());
/// ```
///
/// # Errors
///
/// [`EventError::ClubRoleUnknown`] for anything else.
pub fn check_club_role(raw: &str) -> Result<&'static str, EventError> {
    CLUB_ROLES
        .iter()
        .copied()
        .find(|role| *role == raw)
        .ok_or(EventError::ClubRoleUnknown)
}
