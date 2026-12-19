//! The permissions the ledger routes ask for. Reading is `accounting.view`, which the accounting
//! module already names.

use crate::extract::access::Policy;

/// `accounting.edit`: opening an account in the chart.
pub(super) struct AccountingEdit;
impl Policy for AccountingEdit {
    const ANY_OF: &'static [&'static str] = &["accounting.edit"];
}

/// `accounting.delete`: correcting a posted entry. Like voiding a receipt, it undoes money.
pub(super) struct AccountingDelete;
impl Policy for AccountingDelete {
    const ANY_OF: &'static [&'static str] = &["accounting.delete"];
}

#[cfg(test)]
mod tests {
    use super::{AccountingDelete, AccountingEdit};
    use crate::{accounting::AccountingView, extract::access::Policy};

    #[test]
    fn every_permission_a_ledger_route_asks_for_exists_in_authz() {
        let asked = [
            AccountingView::ANY_OF,
            AccountingEdit::ANY_OF,
            AccountingDelete::ANY_OF,
        ];
        for permission in asked.into_iter().flatten() {
            assert!(
                authz::roles::is_known_permission(permission),
                "{permission} is not a permission"
            );
        }
        assert!(!authz::roles::is_known_permission("accounting.post"));
    }
}
