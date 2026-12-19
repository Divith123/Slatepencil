//! The permissions the message routes ask for. Whoever holds `messages.delete` also reads every
//! conversation and may name who holds one (`access::may_manage`).

use crate::extract::access::Policy;

/// `messages.view`: reading the conversations nobody holds yet and those a person holds.
pub(super) struct MessagesView;
impl Policy for MessagesView {
    const ANY_OF: &'static [&'static str] = &["messages.view"];
}

/// `messages.edit`: starting and answering conversations.
pub(super) struct MessagesEdit;
impl Policy for MessagesEdit {
    const ANY_OF: &'static [&'static str] = &["messages.edit"];
}
