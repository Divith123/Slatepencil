//! The permissions the requests routes ask for. What a person reads in the module, and may decide,
//! follows the type of each request (`routing`), so the routes check no more than this.

use crate::extract::access::Policy;

/// `requests.view`: opening the module.
pub(super) struct RequestsView;
impl Policy for RequestsView {
    const ANY_OF: &'static [&'static str] = &["requests.view"];
}

/// `requests.edit`: raising and acting on requests.
pub(super) struct RequestsEdit;
impl Policy for RequestsEdit {
    const ANY_OF: &'static [&'static str] = &["requests.edit"];
}

/// `requests.delete`: removing requests, and overseeing them all.
pub(super) struct RequestsDelete;
impl Policy for RequestsDelete {
    const ANY_OF: &'static [&'static str] = &["requests.delete"];
}
