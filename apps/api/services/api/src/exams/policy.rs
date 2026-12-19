//! The permissions the exam routes ask for.

use crate::extract::access::Policy;

/// `exams.view`: reading exams, marks and results.
pub(crate) struct ExamsView;
impl Policy for ExamsView {
    const ANY_OF: &'static [&'static str] = &["exams.view"];
}

/// `exams.edit`: setting exams up, entering marks and publishing.
pub(crate) struct ExamsEdit;
impl Policy for ExamsEdit {
    const ANY_OF: &'static [&'static str] = &["exams.edit"];
}

/// `exams.delete`: deleting exams with their marks.
pub(crate) struct ExamsDelete;
impl Policy for ExamsDelete {
    const ANY_OF: &'static [&'static str] = &["exams.delete"];
}
