//! Folding lines into balances, and balances into a trial balance.
//!
//! Everything here adds non-negative whole numbers, so the result does not depend on the order
//! the lines arrive in, and an overflow is reported instead of wrapping.

use std::collections::BTreeMap;

use crate::ledger::{AccountId, AccountKind, Currency, LedgerError, Line, Side};

/// What one account (or one currency) has had debited and credited, in minor units.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Totals {
    /// Everything debited.
    pub debit: i64,
    /// Everything credited.
    pub credit: i64,
}

impl Totals {
    /// Debits minus credits. Every `Totals` this module builds holds two non-negative numbers, so
    /// the difference always fits; a hand-made one saturates instead of overflowing.
    ///
    /// ```
    /// use domain_finance::ledger::Totals;
    ///
    /// assert_eq!(Totals { debit: 700, credit: 200 }.net_debit(), 500);
    /// assert_eq!(Totals { debit: 0, credit: i64::MAX }.net_debit(), -i64::MAX);
    /// ```
    #[must_use]
    pub const fn net_debit(self) -> i64 {
        self.debit.saturating_sub(self.credit)
    }

    fn plus(self, side: Side, minor: i64) -> Result<Self, LedgerError> {
        match side {
            Side::Debit => Ok(Self {
                debit: self.debit.checked_add(minor).ok_or(LedgerError::Overflow)?,
                ..self
            }),
            Side::Credit => Ok(Self {
                credit: self
                    .credit
                    .checked_add(minor)
                    .ok_or(LedgerError::Overflow)?,
                ..self
            }),
        }
    }

    fn merged(self, other: Self) -> Result<Self, LedgerError> {
        Ok(Self {
            debit: self
                .debit
                .checked_add(other.debit)
                .ok_or(LedgerError::Overflow)?,
            credit: self
                .credit
                .checked_add(other.credit)
                .ok_or(LedgerError::Overflow)?,
        })
    }
}

/// Debits and credits of each currency across some lines. An entry balances when every currency
/// in it has equal debits and credits.
///
/// ```
/// use domain_finance::ledger::{currency_totals, AccountId, Currency, Line, Money};
///
/// let usd = Currency::parse("USD").unwrap();
/// let lines = [
///     Line::debit(AccountId::parse("cash").unwrap(), Money::new(300, usd.clone())),
///     Line::credit(AccountId::parse("fees").unwrap(), Money::new(300, usd.clone())),
/// ];
/// let totals = currency_totals(&lines).unwrap();
/// assert_eq!((totals[&usd].debit, totals[&usd].credit), (300, 300));
/// ```
///
/// # Errors
///
/// [`LedgerError::AmountNotPositive`] or [`LedgerError::AmountTooLarge`] for a line that breaks its
/// own rule, [`LedgerError::Overflow`] when a total does not fit.
pub fn currency_totals<'a>(
    lines: impl IntoIterator<Item = &'a Line>,
) -> Result<BTreeMap<Currency, Totals>, LedgerError> {
    let mut by_currency: BTreeMap<Currency, Totals> = BTreeMap::new();
    for line in lines {
        line.check()?;
        let slot = by_currency.entry(line.amount.currency.clone()).or_default();
        *slot = slot.plus(line.side, line.amount.minor)?;
    }
    Ok(by_currency)
}

/// Totals per account and currency: the folded form of any number of entries.
///
/// ```
/// use domain_finance::ledger::{fold, AccountId, Balances, Currency, Line, Money, Totals};
///
/// let usd = Currency::parse("USD").unwrap();
/// let cash = AccountId::parse("cash").unwrap();
/// let lines = [
///     Line::debit(cash.clone(), Money::new(300, usd.clone())),
///     Line::debit(cash.clone(), Money::new(200, usd.clone())),
///     Line::credit(cash.clone(), Money::new(50, usd.clone())),
/// ];
/// let balances: Balances = fold(&lines).unwrap();
/// assert_eq!(balances.get(&cash, &usd), Totals { debit: 500, credit: 50 });
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Balances {
    totals: BTreeMap<(AccountId, Currency), Totals>,
}

impl Balances {
    /// No balances yet.
    ///
    /// ```
    /// use domain_finance::ledger::Balances;
    ///
    /// assert_eq!(Balances::new().iter().count(), 0);
    /// ```
    #[must_use]
    pub const fn new() -> Self {
        Self {
            totals: BTreeMap::new(),
        }
    }

    /// Adds one line.
    ///
    /// ```
    /// use domain_finance::ledger::{AccountId, Balances, Currency, Line, Money};
    ///
    /// let usd = Currency::parse("USD").unwrap();
    /// let mut balances = Balances::new();
    /// balances.add_line(&Line::debit(AccountId::parse("cash").unwrap(), Money::new(5, usd))).unwrap();
    /// assert_eq!(balances.iter().count(), 1);
    /// ```
    ///
    /// # Errors
    ///
    /// The line's own rule ([`Line::check`]) or [`LedgerError::Overflow`].
    pub fn add_line(&mut self, line: &Line) -> Result<(), LedgerError> {
        line.check()?;
        let key = (line.account.clone(), line.amount.currency.clone());
        let slot = self.totals.entry(key).or_default();
        *slot = slot.plus(line.side, line.amount.minor)?;
        Ok(())
    }

    /// Adds totals that were summed elsewhere, such as a database `GROUP BY`.
    ///
    /// ```
    /// use domain_finance::ledger::{AccountId, Balances, Currency, Totals};
    ///
    /// let usd = Currency::parse("USD").unwrap();
    /// let cash = AccountId::parse("cash").unwrap();
    /// let mut balances = Balances::new();
    /// balances.add_totals(cash.clone(), usd.clone(), Totals { debit: 9, credit: 4 }).unwrap();
    /// balances.add_totals(cash.clone(), usd.clone(), Totals { debit: 1, credit: 0 }).unwrap();
    /// assert_eq!(balances.get(&cash, &usd), Totals { debit: 10, credit: 4 });
    /// ```
    ///
    /// # Errors
    ///
    /// [`LedgerError::NegativeTotal`] for a negative total, [`LedgerError::Overflow`].
    pub fn add_totals(
        &mut self,
        account: AccountId,
        currency: Currency,
        totals: Totals,
    ) -> Result<(), LedgerError> {
        if totals.debit < 0 || totals.credit < 0 {
            return Err(LedgerError::NegativeTotal);
        }
        let slot = self.totals.entry((account, currency)).or_default();
        *slot = slot.merged(totals)?;
        Ok(())
    }

    /// Adds every balance of `other`.
    ///
    /// ```
    /// use domain_finance::ledger::{fold, AccountId, Currency, Line, Money};
    ///
    /// let usd = Currency::parse("USD").unwrap();
    /// let a = [Line::debit(AccountId::parse("cash").unwrap(), Money::new(5, usd.clone()))];
    /// let b = [Line::debit(AccountId::parse("cash").unwrap(), Money::new(7, usd.clone()))];
    /// let mut left = fold(&a).unwrap();
    /// left.merge(&fold(&b).unwrap()).unwrap();
    /// assert_eq!(left.get(&AccountId::parse("cash").unwrap(), &usd).debit, 12);
    /// ```
    ///
    /// # Errors
    ///
    /// [`LedgerError::Overflow`].
    pub fn merge(&mut self, other: &Self) -> Result<(), LedgerError> {
        for ((account, currency), totals) in &other.totals {
            self.add_totals(account.clone(), currency.clone(), *totals)?;
        }
        Ok(())
    }

    /// What one account has had debited and credited in one currency; zero when it has had
    /// nothing.
    ///
    /// ```
    /// use domain_finance::ledger::{AccountId, Balances, Currency, Totals};
    ///
    /// let usd = Currency::parse("USD").unwrap();
    /// assert_eq!(Balances::new().get(&AccountId::parse("cash").unwrap(), &usd), Totals::default());
    /// ```
    #[must_use]
    pub fn get(&self, account: &AccountId, currency: &Currency) -> Totals {
        self.totals
            .get(&(account.clone(), currency.clone()))
            .copied()
            .unwrap_or_default()
    }

    /// Every account and currency that has had a movement, in account then currency order.
    ///
    /// ```
    /// use domain_finance::ledger::{fold, AccountId, Currency, Line, Money};
    ///
    /// let usd = Currency::parse("USD").unwrap();
    /// let lines = [
    ///     Line::debit(AccountId::parse("b").unwrap(), Money::new(1, usd.clone())),
    ///     Line::credit(AccountId::parse("a").unwrap(), Money::new(1, usd)),
    /// ];
    /// let books = fold(&lines).unwrap();
    /// let order: Vec<&str> = books.iter().map(|(account, _, _)| account.as_str()).collect();
    /// assert_eq!(order, ["a", "b"]);
    /// ```
    pub fn iter(&self) -> impl Iterator<Item = (&AccountId, &Currency, Totals)> {
        self.totals
            .iter()
            .map(|((account, currency), totals)| (account, currency, *totals))
    }
}

/// Folds lines into balances. The same lines in any order give the same balances.
///
/// ```
/// use domain_finance::ledger::{fold, AccountId, Currency, Line, Money};
///
/// let usd = Currency::parse("USD").unwrap();
/// let mut lines = vec![
///     Line::debit(AccountId::parse("cash").unwrap(), Money::new(300, usd.clone())),
///     Line::credit(AccountId::parse("fees").unwrap(), Money::new(300, usd)),
/// ];
/// let forward = fold(&lines).unwrap();
/// lines.reverse();
/// assert_eq!(fold(&lines).unwrap(), forward);
/// ```
///
/// # Errors
///
/// A line that breaks its own rule, or [`LedgerError::Overflow`].
pub fn fold<'a>(lines: impl IntoIterator<Item = &'a Line>) -> Result<Balances, LedgerError> {
    let mut balances = Balances::new();
    for line in lines {
        balances.add_line(line)?;
    }
    Ok(balances)
}

/// What an account holds on its normal side: positive when it holds what its kind should (an
/// asset with more debits than credits), negative when it has gone the other way.
///
/// ```
/// use domain_finance::ledger::{account_balance, AccountKind, Totals};
///
/// let totals = Totals { debit: 900, credit: 400 };
/// assert_eq!(account_balance(AccountKind::Asset, totals), 500);
/// assert_eq!(account_balance(AccountKind::Liability, totals), -500);
/// ```
#[must_use]
pub const fn account_balance(kind: AccountKind, totals: Totals) -> i64 {
    match kind.normal_side() {
        Side::Debit => totals.net_debit(),
        Side::Credit => totals.net_debit().saturating_neg(),
    }
}

/// One account's line of a trial balance: its net position in one currency, in the column it
/// belongs in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrialRow {
    /// The account.
    pub account: AccountId,
    /// The currency.
    pub currency: Currency,
    /// The net amount when debits exceed credits, else zero.
    pub debit_balance: i64,
    /// The net amount when credits exceed debits, else zero.
    pub credit_balance: i64,
}

/// A trial balance: every account's net position. When every posted entry balanced, the two
/// columns add up to the same figure in every currency.
///
/// ```
/// use domain_finance::ledger::{fold, trial_balance, AccountId, Currency, Line, Money};
///
/// let usd = Currency::parse("USD").unwrap();
/// let lines = [
///     Line::debit(AccountId::parse("cash").unwrap(), Money::new(300, usd.clone())),
///     Line::credit(AccountId::parse("fees").unwrap(), Money::new(300, usd.clone())),
/// ];
/// let trial = trial_balance(&fold(&lines).unwrap());
/// assert!(trial.is_balanced());
/// assert_eq!(trial.rows().len(), 2);
/// assert_eq!(trial.rows()[0].debit_balance, 300);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrialBalance {
    rows: Vec<TrialRow>,
}

impl TrialBalance {
    /// The rows, by account then currency.
    ///
    /// ```
    /// use domain_finance::ledger::{trial_balance, Balances};
    ///
    /// assert!(trial_balance(&Balances::new()).rows().is_empty());
    /// ```
    #[must_use]
    pub fn rows(&self) -> &[TrialRow] {
        &self.rows
    }

    /// The sum of each column, per currency, as `(debit column, credit column)`. Wide enough that
    /// adding rows cannot overflow.
    ///
    /// ```
    /// use domain_finance::ledger::{fold, trial_balance, AccountId, Currency, Line, Money};
    ///
    /// let usd = Currency::parse("USD").unwrap();
    /// let lines = [Line::debit(AccountId::parse("cash").unwrap(), Money::new(300, usd.clone()))];
    /// let trial = trial_balance(&fold(&lines).unwrap());
    /// assert_eq!(trial.column_totals()[&usd], (300, 0));
    /// ```
    #[must_use]
    pub fn column_totals(&self) -> BTreeMap<Currency, (i128, i128)> {
        let mut sums: BTreeMap<Currency, (i128, i128)> = BTreeMap::new();
        for row in &self.rows {
            let slot = sums.entry(row.currency.clone()).or_default();
            slot.0 += i128::from(row.debit_balance);
            slot.1 += i128::from(row.credit_balance);
        }
        sums
    }

    /// Whether the two columns agree in every currency.
    ///
    /// ```
    /// use domain_finance::ledger::{fold, trial_balance, AccountId, Currency, Line, Money};
    ///
    /// let usd = Currency::parse("USD").unwrap();
    /// let lonely = [Line::debit(AccountId::parse("cash").unwrap(), Money::new(300, usd))];
    /// assert!(!trial_balance(&fold(&lonely).unwrap()).is_balanced());
    /// ```
    #[must_use]
    pub fn is_balanced(&self) -> bool {
        self.column_totals()
            .values()
            .all(|(debit, credit)| debit == credit)
    }
}

/// Builds the trial balance of some balances.
///
/// ```
/// use domain_finance::ledger::{trial_balance, Balances};
///
/// assert!(trial_balance(&Balances::new()).is_balanced());
/// ```
#[must_use]
pub fn trial_balance(balances: &Balances) -> TrialBalance {
    let rows = balances
        .iter()
        .map(|(account, currency, totals)| {
            let net = totals.net_debit();
            TrialRow {
                account: account.clone(),
                currency: currency.clone(),
                debit_balance: net.max(0),
                credit_balance: net.saturating_neg().max(0),
            }
        })
        .collect();
    TrialBalance { rows }
}
