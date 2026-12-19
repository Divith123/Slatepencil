//! The permissions the timetable routes ask for.

use crate::extract::access::Policy;

/// `timetable.view`: seeing the week, the periods, the subjects and the cover.
pub(super) struct TimetableView;
impl Policy for TimetableView {
    const ANY_OF: &'static [&'static str] = &["timetable.view"];
}

/// `timetable.edit`: setting lessons, periods, subjects and cover.
pub(super) struct TimetableEdit;
impl Policy for TimetableEdit {
    const ANY_OF: &'static [&'static str] = &["timetable.edit"];
}

/// `timetable.delete`: removing periods and subjects, and the lessons in them.
pub(super) struct TimetableDelete;
impl Policy for TimetableDelete {
    const ANY_OF: &'static [&'static str] = &["timetable.delete"];
}
