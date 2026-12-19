//! The permissions the scholarship routes ask for.

use crate::extract::access::Policy;

/// `scholarships.view`: reading schemes, applications and awards.
pub struct ScholarshipsView;
impl Policy for ScholarshipsView {
    const ANY_OF: &'static [&'static str] = &["scholarships.view"];
}

/// `scholarships.edit`: offering schemes and raising applications.
pub struct ScholarshipsEdit;
impl Policy for ScholarshipsEdit {
    const ANY_OF: &'static [&'static str] = &["scholarships.edit"];
}

/// `scholarships.delete`: deciding applications, taking awards back, closing and removing schemes.
pub struct ScholarshipsDelete;
impl Policy for ScholarshipsDelete {
    const ANY_OF: &'static [&'static str] = &["scholarships.delete"];
}
