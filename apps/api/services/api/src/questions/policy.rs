//! The permissions the question-bank routes ask for.

use crate::extract::access::Policy;

/// `questions.view`: reading the bank with its answer keys, blueprints and drawn papers.
pub(crate) struct QuestionsView;
impl Policy for QuestionsView {
    const ANY_OF: &'static [&'static str] = &["questions.view"];
}

/// `questions.edit`: writing drafts and blueprints, sending them for review and drawing papers.
pub(crate) struct QuestionsEdit;
impl Policy for QuestionsEdit {
    const ANY_OF: &'static [&'static str] = &["questions.edit"];
}

/// `questions.delete`: overseeing the bank: deciding on drafts, retiring and removing.
pub(crate) struct QuestionsDelete;
impl Policy for QuestionsDelete {
    const ANY_OF: &'static [&'static str] = &["questions.delete"];
}
