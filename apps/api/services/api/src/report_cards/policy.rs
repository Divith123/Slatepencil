//! The permissions the report-card routes ask for.

use crate::extract::access::Policy;

/// `exams.view`: reading report cards.
pub(crate) struct ReportCardsView;
impl Policy for ReportCardsView {
    const ANY_OF: &'static [&'static str] = &["exams.view"];
}

/// `exams.edit`: writing remarks and sharing the cards with the families.
pub(crate) struct ReportCardsEdit;
impl Policy for ReportCardsEdit {
    const ANY_OF: &'static [&'static str] = &["exams.edit"];
}
