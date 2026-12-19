//! What the security log asks of a role.

use crate::extract::access::Policy;

/// `settings.security`: reading who got in and out.
pub(super) struct SettingsSecurity;
impl Policy for SettingsSecurity {
    const ANY_OF: &'static [&'static str] = &["settings.security"];
}
