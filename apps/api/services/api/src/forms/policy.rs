//! The permissions the forms routes ask for. Beyond these, whoever wrote a form, the reviewers it
//! names and those who may delete forms are the only ones who read its answers (`model::may_manage`).

use crate::extract::access::Policy;

/// `forms.view`: listing forms and seeing their totals.
pub(super) struct FormsView;
impl Policy for FormsView {
    const ANY_OF: &'static [&'static str] = &["forms.view"];
}

/// `forms.edit`: writing forms and sending them out.
pub(super) struct FormsEdit;
impl Policy for FormsEdit {
    const ANY_OF: &'static [&'static str] = &["forms.edit"];
}

/// `forms.delete`: reading every form's answers, and erasing them.
pub(super) struct FormsDelete;
impl Policy for FormsDelete {
    const ANY_OF: &'static [&'static str] = &["forms.delete"];
}
