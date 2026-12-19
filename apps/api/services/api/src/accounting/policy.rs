//! The permission the accounting routes ask for.

use crate::extract::access::Policy;

/// `accounting.view`: reading the period's figures, journal and adjustments.
pub struct AccountingView;
impl Policy for AccountingView {
    const ANY_OF: &'static [&'static str] = &["accounting.view"];
}
