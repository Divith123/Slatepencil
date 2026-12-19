//! The modules built after the retired API, and who holds their permissions.
//!
//! `data.rs` is generated from that API and a frozen fixture pins it, so it never changes. A module
//! built since lives here, written by hand, one entry when its page ships. A permission is still
//! `<module>.<view|edit|delete>`.

/// The modules here.
pub const MODULES: &[&str] = &["events"];

/// What each role holds from these modules.
const GRANTS: &[(&str, &[&str])] = &[
    ("owner", &["events.view", "events.edit", "events.delete"]),
    ("admin", &["events.view", "events.edit", "events.delete"]),
    ("teacher", &["events.view", "events.edit"]),
    ("front-desk", &["events.view", "events.edit"]),
    ("accountant", &["events.view"]),
    ("gate", &["events.view"]),
    ("canteen", &["events.view"]),
    ("staff", &["events.view"]),
];

/// The permissions a role holds from these modules.
///
/// ```
/// use authz::roles::native::granted_to;
///
/// assert!(granted_to("teacher").contains(&"events.edit"));
/// assert!(!granted_to("teacher").contains(&"events.delete"));
/// assert!(granted_to("nobody").is_empty());
/// ```
#[must_use]
pub fn granted_to(role_id: &str) -> &'static [&'static str] {
    GRANTS
        .iter()
        .find(|(id, _)| *id == role_id)
        .map_or(&[], |(_, held)| held)
}

/// Whether `module` is one of these modules.
///
/// ```
/// use authz::roles::native::is_module;
///
/// assert!(is_module("events"));
/// assert!(!is_module("students"));
/// ```
#[must_use]
pub fn is_module(module: &str) -> bool {
    MODULES.contains(&module)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::roles::{RECORD_ACTIONS, find_role};

    #[test]
    fn every_grant_is_for_a_known_role_and_a_permission_of_these_modules() {
        for (role, held) in GRANTS {
            assert!(
                find_role(role).is_some(),
                "grants for the unknown role {role}"
            );
            for permission in *held {
                let (module, action) = permission.split_once('.').unwrap();
                assert!(MODULES.contains(&module), "{role}: {permission}");
                assert!(RECORD_ACTIONS.contains(&action), "{role}: {permission}");
            }
        }
    }

    #[test]
    fn the_owner_and_the_admin_hold_every_permission_of_every_module() {
        for role in ["owner", "admin"] {
            for module in MODULES {
                for action in RECORD_ACTIONS {
                    let permission = format!("{module}.{action}");
                    assert!(
                        granted_to(role).contains(&permission.as_str()),
                        "{role} lacks {permission}"
                    );
                }
            }
        }
    }

    #[test]
    fn only_the_owner_and_the_admin_may_delete() {
        for (role, held) in GRANTS {
            let deletes = held.iter().any(|p| p.ends_with(".delete"));
            assert_eq!(deletes, matches!(*role, "owner" | "admin"), "{role}");
        }
    }
}
