//! The permissions routes ask for, named once.
//!
//! A route's policy says which role permissions let a member in (`authz` holds the role table). One
//! type per distinct permission set, shared by every module that asks for it.

use crate::extract::access::Policy;

/// `settings.workspace`: changing how the institution is set up.
pub struct SettingsWorkspace;
impl Policy for SettingsWorkspace {
    const ANY_OF: &'static [&'static str] = &["settings.workspace"];
}

/// `students.view`: seeing the register.
pub struct StudentsView;
impl Policy for StudentsView {
    const ANY_OF: &'static [&'static str] = &["students.view"];
}

/// `students.edit`: adding and changing students and their guardians.
pub struct StudentsEdit;
impl Policy for StudentsEdit {
    const ANY_OF: &'static [&'static str] = &["students.edit"];
}

/// `students.delete`: removing students.
pub struct StudentsDelete;
impl Policy for StudentsDelete {
    const ANY_OF: &'static [&'static str] = &["students.delete"];
}

/// `calendar.view`: seeing the school calendar.
pub struct CalendarView;
impl Policy for CalendarView {
    const ANY_OF: &'static [&'static str] = &["calendar.view"];
}

/// `calendar.edit`: adding and changing calendar entries.
pub struct CalendarEdit;
impl Policy for CalendarEdit {
    const ANY_OF: &'static [&'static str] = &["calendar.edit"];
}

/// `calendar.delete`: removing calendar entries.
pub struct CalendarDelete;
impl Policy for CalendarDelete {
    const ANY_OF: &'static [&'static str] = &["calendar.delete"];
}

/// `library.view`: seeing the catalogue, the loans and the lending rules.
pub struct LibraryView;
impl Policy for LibraryView {
    const ANY_OF: &'static [&'static str] = &["library.view"];
}

/// `library.edit`: adding books, lending, renewing, taking back and setting the rules.
pub struct LibraryEdit;
impl Policy for LibraryEdit {
    const ANY_OF: &'static [&'static str] = &["library.edit"];
}

/// `library.delete`: taking a book off the shelf.
pub struct LibraryDelete;
impl Policy for LibraryDelete {
    const ANY_OF: &'static [&'static str] = &["library.delete"];
}
