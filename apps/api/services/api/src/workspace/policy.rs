//! What the members screens ask of a role.

use crate::extract::access::Policy;

/// `settings.members`: inviting, removing and changing the role of people.
pub(super) struct SettingsMembers;
impl Policy for SettingsMembers {
    const ANY_OF: &'static [&'static str] = &["settings.members"];
}

/// `settings.members` or `settings.roles`: reading the roles and who holds them.
pub(super) struct MembersOrRoles;
impl Policy for MembersOrRoles {
    const ANY_OF: &'static [&'static str] = &["settings.members", "settings.roles"];
}
