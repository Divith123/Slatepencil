//! Who may approve: not the one who wrote the thing, unless nobody else could.

/// How an approval stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Approval {
    /// A second person approves.
    Independent,
    /// The founder approves their own work, since nobody else holds the right.
    SelfApproved,
    /// Another person must approve this.
    Refused,
}

/// Whether the person may approve work written (or sent for review) by `writers`: another person
/// must. The founder may approve their own work only when nobody else holds the right to, since a
/// school of one cannot be checked by a second person.
///
/// ```
/// use domain_academic::questions::{Approval, approval};
///
/// assert_eq!(approval(&[Some("m1")], "m2", false, true), Approval::Independent);
/// assert_eq!(approval(&[Some("m1")], "m1", true, false), Approval::SelfApproved);
/// assert_eq!(approval(&[Some("m1")], "m1", true, true), Approval::Refused);
/// assert_eq!(approval(&[Some("m1")], "m1", false, false), Approval::Refused);
/// ```
#[must_use]
pub fn approval(
    writers: &[Option<&str>],
    member: &str,
    is_owner: bool,
    another_approver_exists: bool,
) -> Approval {
    if !writers.contains(&Some(member)) {
        return Approval::Independent;
    }
    if !is_owner || another_approver_exists {
        return Approval::Refused;
    }
    Approval::SelfApproved
}
