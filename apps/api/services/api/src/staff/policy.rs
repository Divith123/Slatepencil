//! The permissions the staff register asks for.

use crate::extract::access::Policy;

/// `staff.view`: reading the register.
pub(super) struct StaffView;
impl Policy for StaffView {
    const ANY_OF: &'static [&'static str] = &["staff.view"];
}

/// `staff.edit`: adding and changing staff, and inviting them to sign in.
pub(super) struct StaffEdit;
impl Policy for StaffEdit {
    const ANY_OF: &'static [&'static str] = &["staff.edit"];
}

/// `staff.delete`: deleting staff records.
pub(super) struct StaffDelete;
impl Policy for StaffDelete {
    const ANY_OF: &'static [&'static str] = &["staff.delete"];
}
