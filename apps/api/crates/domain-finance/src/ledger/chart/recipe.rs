//! What each money event does to the accounts, as whole numbers.

use std::collections::BTreeMap;

use super::Slot;
use crate::accounting::account_for_method;

/// The net movement of some slots: positive for a debit, negative for a credit. A movement made by
/// one event adds up to nothing, which is what makes its journal balance.
///
/// ```
/// use domain_finance::ledger::{Net, Slot};
///
/// let charge = Net::charge(100_000, 10_000);
/// assert_eq!(charge.get(Slot::Receivable), 90_000);
/// assert_eq!(charge.get(Slot::Discounts), 10_000);
/// assert_eq!(charge.get(Slot::FeeIncome), -100_000);
/// assert!(charge.is_balanced());
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Net {
    by_slot: BTreeMap<Slot, i128>,
}

impl Net {
    /// A movement that has not moved anything.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            by_slot: BTreeMap::new(),
        }
    }

    /// Adds to the debit side of a slot. A negative amount takes from it.
    pub fn debit(&mut self, slot: Slot, minor: i64) {
        self.add(slot, i128::from(minor));
    }

    /// Adds to the credit side of a slot. A negative amount takes from it.
    pub fn credit(&mut self, slot: Slot, minor: i64) {
        self.add(slot, -i128::from(minor));
    }

    fn add(&mut self, slot: Slot, minor: i128) {
        let held = self.by_slot.entry(slot).or_default();
        *held += minor;
        if *held == 0 {
            self.by_slot.remove(&slot);
        }
    }

    /// The net debit of a slot (negative when it is a net credit); zero for a slot not moved.
    #[must_use]
    pub fn get(&self, slot: Slot) -> i128 {
        self.by_slot.get(&slot).copied().unwrap_or_default()
    }

    /// The slots that moved and by how much, in the order of the chart.
    pub fn iter(&self) -> impl Iterator<Item = (Slot, i128)> + '_ {
        self.by_slot.iter().map(|(slot, minor)| (*slot, *minor))
    }

    /// Whether nothing moved.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.by_slot.is_empty()
    }

    /// Whether the debits and the credits are equal.
    #[must_use]
    pub fn is_balanced(&self) -> bool {
        self.by_slot.values().sum::<i128>() == 0
    }

    /// What has to be posted to take the books from `posted` to `self`: each slot's difference,
    /// slots with no difference left out. Posting it after `posted` leaves exactly `self`.
    ///
    /// ```
    /// use domain_finance::ledger::{Net, Slot};
    ///
    /// let posted = Net::charge(100_000, 0);
    /// let now = Net::charge(100_000, 25_000);
    /// let step = now.minus(&posted);
    /// assert_eq!(step.get(Slot::Receivable), -25_000);
    /// assert_eq!(step.get(Slot::Discounts), 25_000);
    /// assert_eq!(step.get(Slot::FeeIncome), 0);
    /// assert!(now.minus(&now).is_zero());
    /// ```
    #[must_use]
    pub fn minus(&self, posted: &Self) -> Self {
        let mut step = self.clone();
        for (slot, minor) in posted.iter() {
            step.add(slot, -minor);
        }
        step
    }

    /// A bill: the student owes what is left after the concession, the concession is its own line,
    /// and the whole amount is earned.
    #[must_use]
    pub fn charge(amount: i64, discount: i64) -> Self {
        let mut net = Self::new();
        net.debit(Slot::Receivable, amount.saturating_sub(discount));
        net.debit(Slot::Discounts, discount);
        net.credit(Slot::FeeIncome, amount);
        net
    }

    /// Money received from a student: the cash box or the bank takes it, the debt lets it go.
    #[must_use]
    pub fn payment(method: &str, amount: i64) -> Self {
        let mut net = Self::new();
        net.debit(Slot::from(account_for_method(method)), amount);
        net.credit(Slot::Receivable, amount);
        net
    }

    /// Money sent back to a payer: the refunds account takes it, the account it came in through
    /// lets it go.
    #[must_use]
    pub fn refund(method: &str, amount: i64) -> Self {
        let mut net = Self::new();
        net.debit(Slot::Refunds, amount);
        net.credit(Slot::from(account_for_method(method)), amount);
        net
    }

    /// A scholarship taking money off bills: a concession, and a debt that is smaller by as much.
    #[must_use]
    pub fn scholarship(funded: i64) -> Self {
        let mut net = Self::new();
        net.debit(Slot::Discounts, funded);
        net.credit(Slot::Receivable, funded);
        net
    }

    /// A posted pay run. Gross pay is the expense; what staff are owed and what was held back are
    /// both owed to someone. Only totals appear, never one person's pay.
    #[must_use]
    pub fn payroll(gross: i64, deductions: i64, net_pay: i64) -> Self {
        let mut net = Self::new();
        net.debit(Slot::PayrollExpense, gross);
        net.credit(Slot::PayrollPayable, net_pay);
        net.credit(Slot::DeductionsPayable, deductions);
        net
    }

    /// A movement of a canteen wallet. `kind` is the wallet ledger's: `topup`, `purchase`,
    /// `refund`, `plan` or `adjustment`; `delta` is the change to the wallet (negative takes money
    /// out) and `method` is how a top-up was paid. `None` for a kind that is not known or a delta
    /// of the wrong sign, which the wallet's own rules rule out.
    ///
    /// ```
    /// use domain_finance::ledger::{Net, Slot};
    ///
    /// let topup = Net::wallet("topup", 2_000, Some("cash")).unwrap();
    /// assert_eq!(topup.get(Slot::Cash), 2_000);
    /// assert_eq!(topup.get(Slot::CanteenWallet), -2_000);
    ///
    /// let lunch = Net::wallet("purchase", -450, None).unwrap();
    /// assert_eq!(lunch.get(Slot::CanteenWallet), 450);
    /// assert_eq!(lunch.get(Slot::CanteenSales), -450);
    ///
    /// let correction = Net::wallet("adjustment", -100, None).unwrap();
    /// assert_eq!(correction.get(Slot::Suspense), -100);
    /// assert!(Net::wallet("purchase", 450, None).is_none());
    /// ```
    #[must_use]
    pub fn wallet(kind: &str, delta: i64, method: Option<&str>) -> Option<Self> {
        let mut net = Self::new();
        match (kind, delta.signum()) {
            ("topup", 1) => {
                net.debit(Slot::from(account_for_method(method?)), delta);
                net.credit(Slot::CanteenWallet, delta);
            }
            ("purchase" | "plan", -1) => {
                net.debit(Slot::CanteenWallet, -delta);
                net.credit(Slot::CanteenSales, -delta);
            }
            ("refund", 1) => {
                net.debit(Slot::CanteenSales, delta);
                net.credit(Slot::CanteenWallet, delta);
            }
            ("adjustment", 1) => {
                net.debit(Slot::Suspense, delta);
                net.credit(Slot::CanteenWallet, delta);
            }
            ("adjustment", -1) => {
                net.debit(Slot::CanteenWallet, -delta);
                net.credit(Slot::Suspense, -delta);
            }
            _ => return None,
        }
        Some(net)
    }
}

impl From<crate::accounting::Account> for Slot {
    fn from(account: crate::accounting::Account) -> Self {
        use crate::accounting::Account;
        match account {
            Account::Cash => Self::Cash,
            Account::Bank => Self::Bank,
            Account::Receivable => Self::Receivable,
            Account::Revenue => Self::FeeIncome,
            Account::Discounts => Self::Discounts,
            Account::Refunds => Self::Refunds,
            Account::Salaries => Self::PayrollExpense,
            Account::Withheld => Self::DeductionsPayable,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_recipe_balances_and_a_kind_with_the_wrong_sign_is_refused() {
        let all = [
            Net::charge(1_000, 0),
            Net::charge(1_000, 1_000),
            Net::payment("other", 5),
            Net::payment("cheque", 5),
            Net::refund("card", 5),
            Net::scholarship(7),
            Net::payroll(900, 100, 800),
            Net::payroll(100, 300, -200),
        ];
        for net in all {
            assert!(net.is_balanced(), "{net:?}");
        }
        for (kind, delta) in [
            ("topup", 9),
            ("purchase", -9),
            ("plan", -9),
            ("refund", 9),
            ("adjustment", 9),
            ("adjustment", -9),
        ] {
            let net = Net::wallet(kind, delta, Some("online")).unwrap();
            assert!(net.is_balanced(), "{kind}");
        }
        assert!(Net::wallet("topup", 9, None).is_none());
        assert!(Net::wallet("topup", -9, Some("cash")).is_none());
        assert!(Net::wallet("refund", -9, None).is_none());
        assert!(Net::wallet("gift", 9, None).is_none());
        assert!(Net::wallet("adjustment", 0, None).is_none());
    }

    #[test]
    fn a_step_from_what_is_posted_to_what_is_wanted_leaves_exactly_what_is_wanted() {
        let posted = Net::charge(500, 0);
        let wanted = Net::charge(300, 100);
        let step = wanted.minus(&posted);
        let mut after = posted.clone();
        for (slot, minor) in step.iter() {
            after.add(slot, minor);
        }
        assert_eq!(after, wanted);
        assert!(step.is_balanced());
    }

    #[test]
    fn a_charge_with_no_discount_has_no_discount_line() {
        assert_eq!(Net::charge(500, 0).iter().count(), 2);
    }
}
