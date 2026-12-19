//! Keys and webhooks are a way into the institution, so only those who may change who can get in
//! (`settings.security`) manage them.

use crate::extract::access::Policy;

/// `settings.security`.
pub struct SettingsSecurity;
impl Policy for SettingsSecurity {
    const ANY_OF: &'static [&'static str] = &["settings.security"];
}
