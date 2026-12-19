//! The permission each import asks for: the same one the matching screen asks for to add one by
//! hand, because a file is no way round the rules.

use crate::extract::access::Policy;

/// `timetable.edit`: subjects.
pub struct TimetableEdit;
impl Policy for TimetableEdit {
    const ANY_OF: &'static [&'static str] = &["timetable.edit"];
}

/// `fees.edit`: fee lines and opening dues.
pub struct FeesEdit;
impl Policy for FeesEdit {
    const ANY_OF: &'static [&'static str] = &["fees.edit"];
}

/// `admissions.edit`: enquiries.
pub struct AdmissionsEdit;
impl Policy for AdmissionsEdit {
    const ANY_OF: &'static [&'static str] = &["admissions.edit"];
}

/// `settings.members`: inviting people.
pub struct SettingsMembers;
impl Policy for SettingsMembers {
    const ANY_OF: &'static [&'static str] = &["settings.members"];
}

/// `transport.edit`: seats on a route.
pub struct TransportEdit;
impl Policy for TransportEdit {
    const ANY_OF: &'static [&'static str] = &["transport.edit"];
}
