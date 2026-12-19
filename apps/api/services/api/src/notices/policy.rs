//! The permissions the notice routes ask for. Whoever holds `communication.delete` also reads and
//! changes every notice, drafts included (`model::may_manage_all`).

use crate::extract::access::Policy;

/// `communication.view`: reading notices.
pub(super) struct CommunicationView;
impl Policy for CommunicationView {
    const ANY_OF: &'static [&'static str] = &["communication.view"];
}

/// `communication.edit`: writing, publishing and reminding.
pub(super) struct CommunicationEdit;
impl Policy for CommunicationEdit {
    const ANY_OF: &'static [&'static str] = &["communication.edit"];
}
