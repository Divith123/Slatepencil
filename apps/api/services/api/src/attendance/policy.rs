//! The permissions the attendance routes ask for.

use crate::extract::access::Policy;

/// `attendance.view`: seeing registers, reports and a student's marks.
pub(super) struct AttendanceView;
impl Policy for AttendanceView {
    const ANY_OF: &'static [&'static str] = &["attendance.view"];
}

/// `attendance.edit`: taking and correcting registers.
pub(super) struct AttendanceEdit;
impl Policy for AttendanceEdit {
    const ANY_OF: &'static [&'static str] = &["attendance.edit"];
}
