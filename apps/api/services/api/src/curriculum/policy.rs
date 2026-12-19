//! The permissions the curriculum routes ask for.

use crate::extract::access::Policy;

/// `curriculum.view`: reading every syllabus.
pub(super) struct CurriculumView;
impl Policy for CurriculumView {
    const ANY_OF: &'static [&'static str] = &["curriculum.view"];
}

/// `curriculum.edit`: writing the plan and marking topics taught (for what the person teaches).
pub(super) struct CurriculumEdit;
impl Policy for CurriculumEdit {
    const ANY_OF: &'static [&'static str] = &["curriculum.edit"];
}

/// `curriculum.delete`: removing a syllabus; the people who oversee teaching hold it.
pub(super) struct CurriculumDelete;
impl Policy for CurriculumDelete {
    const ANY_OF: &'static [&'static str] = &["curriculum.delete"];
}
