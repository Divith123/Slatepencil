//! Roles and what each may do. This is the single definition: the members screens read the same
//! data through `GET /v1/roles`, and every endpoint that needs a permission checks it here.
//!
//! `data.rs` holds the roles and modules of the retired API: generated, frozen, never edited. A module
//! built since is added by hand in [`native`]. Ask this module for a role's permissions, not
//! `data.rs`, so both are counted.
//!
//! ```
//! use authz::{can, find_role, is_portal_role};
//!
//! assert!(can("accountant", "fees.edit"));
//! assert!(!can("teacher", "fees.view"));
//! assert!(!can("guardian", "students.view")); // a parent holds no permission
//! assert!(is_portal_role("guardian"));
//! assert_eq!(find_role("front-desk").map(|r| r.label), Some("Front office"));
//! ```

mod data;
pub mod native;

pub use data::{MODULES, RECORD_ACTIONS, ROLES, SETTINGS_FLAGS};

/// A permission such as `fees.edit` or `settings.members`.
pub type Permission = &'static str;

/// One role: what it is called and what it may do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoleDefinition {
    /// The id stored in `workspace_member.role`.
    pub id: &'static str,
    /// What people call it.
    pub label: &'static str,
    /// A sentence about it; may hold `{term}` placeholders the web app fills in.
    pub description: &'static str,
    /// Which icon the members screens draw.
    pub icon: &'static str,
    /// Whether people can be given this role. The owner role belongs to the founder alone.
    pub assignable: bool,
    /// Everything it may do.
    pub permissions: &'static [&'static str],
}

/// The founder's role: full access, and the only one that cannot be removed.
pub const OWNER_ROLE: &str = "owner";
/// The role people get when none is chosen.
pub const DEFAULT_ROLE: &str = "staff";
/// The role of a parent or guardian invited to the portal. It holds no permission and is left out
/// of [`ROLES`] on purpose; what a parent can open is decided by the portal alone.
pub const PORTAL_ROLE: &str = "guardian";

/// Whether `id` is the parent portal's role.
#[must_use]
pub fn is_portal_role(id: &str) -> bool {
    id == PORTAL_ROLE
}

/// The role with this id, if there is one.
#[must_use]
pub fn find_role(id: &str) -> Option<&'static RoleDefinition> {
    ROLES.iter().find(|role| role.id == id)
}

/// Whether a role may do something. An unknown role may do nothing.
#[must_use]
pub fn can(role_id: &str, permission: &str) -> bool {
    find_role(role_id).is_some_and(|role| role.permissions.contains(&permission))
        || native::granted_to(role_id).contains(&permission)
}

/// Everything a role may do, from both tables.
///
/// ```
/// use authz::roles::permissions_of;
///
/// let teacher = permissions_of("teacher");
/// assert!(teacher.contains(&"homework.edit") && teacher.contains(&"events.edit"));
/// assert!(permissions_of("nobody").is_empty());
/// ```
#[must_use]
pub fn permissions_of(role_id: &str) -> Vec<&'static str> {
    let mut held: Vec<&'static str> =
        find_role(role_id).map_or_else(Vec::new, |role| role.permissions.to_vec());
    held.extend_from_slice(native::granted_to(role_id));
    held
}

/// What a role is called to a person, the parent's included. An unknown id is shown as it is.
#[must_use]
pub fn role_label(id: &str) -> String {
    if is_portal_role(id) {
        "Parent".to_owned()
    } else {
        find_role(id).map_or_else(|| id.to_owned(), |role| role.label.to_owned())
    }
}

/// Whether people can be given this role from the members screens.
#[must_use]
pub fn is_assignable_role(id: &str) -> bool {
    find_role(id).is_some_and(|role| role.assignable)
}

/// Whether `permission` names something a role can hold: `<module>.<view|edit|delete>` or
/// `settings.<flag>`.
#[must_use]
pub fn is_known_permission(permission: &str) -> bool {
    match permission.split_once('.') {
        Some(("settings", flag)) => SETTINGS_FLAGS.contains(&flag),
        Some((module, action)) => {
            (MODULES.contains(&module) || native::is_module(module))
                && RECORD_ACTIONS.contains(&action)
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_permission_a_role_holds_is_a_known_permission() {
        for role in ROLES {
            for permission in permissions_of(role.id) {
                assert!(
                    is_known_permission(permission),
                    "{} holds {permission}",
                    role.id
                );
            }
        }
    }

    #[test]
    fn owner_and_admin_hold_everything() {
        let all =
            (MODULES.len() + native::MODULES.len()) * RECORD_ACTIONS.len() + SETTINGS_FLAGS.len();
        assert_eq!(permissions_of("owner").len(), all);
        assert_eq!(permissions_of("admin").len(), all);
    }

    #[test]
    fn only_the_owner_is_not_assignable() {
        let fixed: Vec<_> = ROLES
            .iter()
            .filter(|r| !r.assignable)
            .map(|r| r.id)
            .collect();
        assert_eq!(fixed, [OWNER_ROLE]);
        assert!(
            is_assignable_role("staff")
                && !is_assignable_role("owner")
                && !is_assignable_role("guardian")
        );
    }

    #[test]
    fn the_gate_officer_and_the_cashier_see_only_what_they_need() {
        assert!(
            can("gate", "gate.edit") && !can("gate", "students.view") && !can("gate", "fees.view")
        );
        assert!(
            can("canteen", "canteen.edit")
                && !can("canteen", "wallets.view")
                && !can("canteen", "diets.view")
        );
    }

    #[test]
    fn unknown_roles_and_permissions_grant_nothing() {
        assert!(!can("nobody", "students.view"));
        assert!(!can("owner", "students.fly"));
        assert!(
            !is_known_permission("students")
                && !is_known_permission("settings.fly")
                && !is_known_permission("fly.view")
        );
    }

    #[test]
    fn labels_cover_parents_and_unknown_ids() {
        assert_eq!(role_label("guardian"), "Parent");
        assert_eq!(role_label("front-desk"), "Front office");
        assert_eq!(role_label("mystery"), "mystery");
    }

    #[test]
    fn a_module_built_after_the_retired_api_is_known_and_granted_by_role() {
        assert!(is_known_permission("events.view") && is_known_permission("events.delete"));
        assert!(!is_known_permission("events.fly"));
        assert!(can("teacher", "events.edit") && !can("teacher", "events.delete"));
        assert!(can("admin", "events.delete") && can("owner", "events.delete"));
        assert!(can("gate", "events.view") && !can("gate", "events.edit"));
        assert!(!can("guardian", "events.view") && !can("nobody", "events.view"));
    }
}
