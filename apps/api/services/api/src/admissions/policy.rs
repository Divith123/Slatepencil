//! The permissions the admissions routes ask for.

use crate::extract::access::Policy;

/// `admissions.view`: seeing applicants and leads.
pub(super) struct AdmissionsView;
impl Policy for AdmissionsView {
    const ANY_OF: &'static [&'static str] = &["admissions.view"];
}

/// `admissions.edit`: recording enquiries, moving applicants and enrolling them.
pub(super) struct AdmissionsEdit;
impl Policy for AdmissionsEdit {
    const ANY_OF: &'static [&'static str] = &["admissions.edit"];
}

/// `admissions.delete`: removing applicants.
pub(super) struct AdmissionsDelete;
impl Policy for AdmissionsDelete {
    const ANY_OF: &'static [&'static str] = &["admissions.delete"];
}
