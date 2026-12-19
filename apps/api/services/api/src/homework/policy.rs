//! The permissions the homework routes ask for.

use crate::extract::access::Policy;

/// `homework.view`: seeing assignments and how their work stands.
pub(super) struct HomeworkView;
impl Policy for HomeworkView {
    const ANY_OF: &'static [&'static str] = &["homework.view"];
}

/// `homework.edit`: setting assignments and recording what came in (for what the person teaches).
pub(super) struct HomeworkEdit;
impl Policy for HomeworkEdit {
    const ANY_OF: &'static [&'static str] = &["homework.edit"];
}

/// `homework.delete`: removing assignments; the people who oversee homework hold it.
pub(super) struct HomeworkDelete;
impl Policy for HomeworkDelete {
    const ANY_OF: &'static [&'static str] = &["homework.delete"];
}
