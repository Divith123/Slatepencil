//! The chart of accounts every institution starts with, and the recipes that turn a school's money
//! events into the net movement of those accounts.
//!
//! An institution's books use a [`Slot`] for each kind of money: cash, the bank, what students owe,
//! what was earned, and so on. A slot has a fixed [`code`](Slot::code), a name and an
//! [`AccountKind`]; the account that stands for it in one institution is found through that
//! institution's [`Chart`]. The recipes in [`Net`] say, for each event (a payment, a refund, a pay
//! run, a wallet top-up), which slots move and by how much, as plain whole numbers. Turning a [`Net`]
//! into lines is [`Chart::lines`]; the difference between what the books hold for a document and what
//! the document says now is [`Net::minus`].
//!
//! ```
//! use domain_finance::ledger::{AccountId, Chart, Currency, Net, Slot};
//!
//! let usd = Currency::parse("USD").unwrap();
//! let chart = Chart::new(
//!     usd,
//!     Slot::ALL.iter().map(|slot| (*slot, AccountId::parse(slot.code()).unwrap())),
//! )
//! .unwrap();
//!
//! // A parent pays 1,500.00 by bank transfer against fees the school had billed.
//! let payment = Net::payment("bank-transfer", 150_000);
//! let lines = chart.lines(&payment).unwrap();
//! assert_eq!(lines.len(), 2);
//! assert_eq!(lines[0].account.as_str(), Slot::Bank.code());
//! assert!(payment.is_balanced());
//! ```

mod recipe;

use std::collections::BTreeMap;

pub use recipe::Net;

use crate::ledger::{AccountId, AccountKind, Currency, LedgerError, Line, Money, Side};

/// A kind of money in the books. The order here is the order lines are written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Slot {
    /// Cash in the box.
    Cash,
    /// The bank account.
    Bank,
    /// What students owe for fees already billed.
    Receivable,
    /// Money that arrived or left without a document to explain it yet.
    Suspense,
    /// What the canteen owes students: the balances of their wallets.
    CanteenWallet,
    /// Pay owed to staff for runs that were posted.
    PayrollPayable,
    /// Deductions held back from pay and waiting to be paid over.
    DeductionsPayable,
    /// Fees earned when they were billed.
    FeeIncome,
    /// Food and drink sold at the canteen.
    CanteenSales,
    /// Concessions and scholarships taken off bills.
    Discounts,
    /// Money sent back to payers.
    Refunds,
    /// Salaries and wages.
    PayrollExpense,
}

impl Slot {
    /// Every slot, in the order of the chart.
    pub const ALL: [Self; 12] = [
        Self::Cash,
        Self::Bank,
        Self::Receivable,
        Self::Suspense,
        Self::CanteenWallet,
        Self::PayrollPayable,
        Self::DeductionsPayable,
        Self::FeeIncome,
        Self::CanteenSales,
        Self::Discounts,
        Self::Refunds,
        Self::PayrollExpense,
    ];

    /// The code the account is known by in an institution whose books are in the currency the
    /// chart was first opened in.
    ///
    /// ```
    /// use domain_finance::ledger::Slot;
    ///
    /// assert_eq!(Slot::Cash.code(), "1000");
    /// assert_eq!(Slot::Receivable.code(), "1200");
    /// assert_eq!(Slot::PayrollExpense.code(), "5300");
    /// ```
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Cash => "1000",
            Self::Bank => "1010",
            Self::Receivable => "1200",
            Self::Suspense => "1900",
            Self::CanteenWallet => "2100",
            Self::PayrollPayable => "2200",
            Self::DeductionsPayable => "2210",
            Self::FeeIncome => "4000",
            Self::CanteenSales => "4100",
            Self::Discounts => "5100",
            Self::Refunds => "5200",
            Self::PayrollExpense => "5300",
        }
    }

    /// What the account is called.
    ///
    /// ```
    /// use domain_finance::ledger::Slot;
    ///
    /// assert_eq!(Slot::Receivable.name(), "Fees receivable");
    /// ```
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Cash => "Cash on hand",
            Self::Bank => "Bank account",
            Self::Receivable => "Fees receivable",
            Self::Suspense => "Suspense",
            Self::CanteenWallet => "Canteen wallet balances",
            Self::PayrollPayable => "Payroll payable",
            Self::DeductionsPayable => "Deductions payable",
            Self::FeeIncome => "Fee revenue",
            Self::CanteenSales => "Canteen sales",
            Self::Discounts => "Discounts & scholarships",
            Self::Refunds => "Refunds & adjustments",
            Self::PayrollExpense => "Salaries & wages",
        }
    }

    /// What the account stands for.
    ///
    /// ```
    /// use domain_finance::ledger::{AccountKind, Slot};
    ///
    /// assert_eq!(Slot::CanteenWallet.kind(), AccountKind::Liability);
    /// assert_eq!(Slot::FeeIncome.kind(), AccountKind::Income);
    /// assert_eq!(Slot::Discounts.kind(), AccountKind::Expense);
    /// ```
    #[must_use]
    pub const fn kind(self) -> AccountKind {
        match self {
            Self::Cash | Self::Bank | Self::Receivable | Self::Suspense => AccountKind::Asset,
            Self::CanteenWallet | Self::PayrollPayable | Self::DeductionsPayable => {
                AccountKind::Liability
            }
            Self::FeeIncome | Self::CanteenSales => AccountKind::Income,
            Self::Discounts | Self::Refunds | Self::PayrollExpense => AccountKind::Expense,
        }
    }

    /// The code of this slot's account in `currency`: the plain [`code`](Self::code) when the
    /// account is the one opened in that currency, else the code followed by a dot and the
    /// currency, so an institution that changes currency opens a second set of accounts instead of
    /// mixing two currencies in one.
    ///
    /// ```
    /// use domain_finance::ledger::{Currency, Slot};
    ///
    /// let eur = Currency::parse("EUR").unwrap();
    /// assert_eq!(Slot::Cash.code_in(&eur, true), "1000");
    /// assert_eq!(Slot::Cash.code_in(&eur, false), "1000.EUR");
    /// ```
    #[must_use]
    pub fn code_in(self, currency: &Currency, plain: bool) -> String {
        if plain {
            self.code().to_owned()
        } else {
            format!("{}.{currency}", self.code())
        }
    }

    /// The slot a code belongs to, with or without a currency suffix.
    ///
    /// ```
    /// use domain_finance::ledger::Slot;
    ///
    /// assert_eq!(Slot::from_code("1200"), Some(Slot::Receivable));
    /// assert_eq!(Slot::from_code("1200.EUR"), Some(Slot::Receivable));
    /// assert_eq!(Slot::from_code("1200.eur"), None);
    /// assert_eq!(Slot::from_code("1201"), None);
    /// ```
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        let (base, suffix) = code
            .split_once('.')
            .map_or((code, None), |(b, s)| (b, Some(s)));
        if let Some(currency) = suffix
            && Currency::parse(currency).is_err()
        {
            return None;
        }
        Self::ALL.into_iter().find(|slot| slot.code() == base)
    }
}

/// Whether a code belongs to the chart the system keeps itself. Accounts opened by hand may not use
/// one, so a person cannot take the place of an account the postings rely on.
///
/// ```
/// use domain_finance::ledger::is_reserved_code;
///
/// assert!(is_reserved_code("1000"));
/// assert!(is_reserved_code("4100.EUR"));
/// assert!(!is_reserved_code("1001"));
/// assert!(!is_reserved_code("6000"));
/// ```
#[must_use]
pub fn is_reserved_code(code: &str) -> bool {
    Slot::from_code(code).is_some()
}

/// The accounts one institution's postings use, one per [`Slot`], all in one currency.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chart {
    currency: Currency,
    accounts: BTreeMap<Slot, AccountId>,
}

impl Chart {
    /// Builds a chart from the account of each slot.
    ///
    /// ```
    /// use domain_finance::ledger::{AccountId, Chart, Currency, Slot};
    ///
    /// let usd = Currency::parse("USD").unwrap();
    /// let all = Slot::ALL.map(|slot| (slot, AccountId::parse(slot.code()).unwrap()));
    /// assert!(Chart::new(usd.clone(), all.clone()).is_ok());
    /// assert!(Chart::new(usd, all.into_iter().skip(1)).is_err());
    /// ```
    ///
    /// # Errors
    ///
    /// [`LedgerError::Empty`] when a slot has no account.
    pub fn new(
        currency: Currency,
        accounts: impl IntoIterator<Item = (Slot, AccountId)>,
    ) -> Result<Self, LedgerError> {
        let accounts: BTreeMap<Slot, AccountId> = accounts.into_iter().collect();
        if Slot::ALL.iter().any(|slot| !accounts.contains_key(slot)) {
            return Err(LedgerError::Empty {
                field: "chart account",
            });
        }
        Ok(Self { currency, accounts })
    }

    /// The currency of every account in the chart.
    #[must_use]
    pub const fn currency(&self) -> &Currency {
        &self.currency
    }

    /// The slot an account stands for, or `None` for an account opened by hand.
    ///
    /// ```
    /// use domain_finance::ledger::{AccountId, Chart, Currency, Slot};
    ///
    /// let chart = Chart::new(
    ///     Currency::parse("USD").unwrap(),
    ///     Slot::ALL.map(|slot| (slot, AccountId::parse(&format!("a-{}", slot.code())).unwrap())),
    /// )
    /// .unwrap();
    /// assert_eq!(chart.slot_of(&AccountId::parse("a-1200").unwrap()), Some(Slot::Receivable));
    /// assert_eq!(chart.slot_of(&AccountId::parse("other").unwrap()), None);
    /// ```
    #[must_use]
    pub fn slot_of(&self, account: &AccountId) -> Option<Slot> {
        self.accounts
            .iter()
            .find_map(|(slot, id)| (id == account).then_some(*slot))
    }

    /// The account of a slot.
    #[must_use]
    pub fn account(&self, slot: Slot) -> Option<&AccountId> {
        self.accounts.get(&slot)
    }

    /// The lines of a movement: a debit for each slot that went up on the debit side, a credit for
    /// each that went the other way, in the order of the chart. A slot that did not move has no
    /// line.
    ///
    /// ```
    /// use domain_finance::ledger::{AccountId, Chart, Currency, Net, Side, Slot};
    ///
    /// let chart = Chart::new(
    ///     Currency::parse("USD").unwrap(),
    ///     Slot::ALL.map(|slot| (slot, AccountId::parse(slot.code()).unwrap())),
    /// )
    /// .unwrap();
    /// let lines = chart.lines(&Net::refund("cash", 500)).unwrap();
    /// assert_eq!((lines[0].side, lines[1].side), (Side::Credit, Side::Debit));
    /// assert_eq!(lines[0].account.as_str(), "1000");
    /// ```
    ///
    /// # Errors
    ///
    /// [`LedgerError::Empty`] for a slot the chart lacks, which [`Chart::new`] rules out.
    pub fn lines(&self, net: &Net) -> Result<Vec<Line>, LedgerError> {
        net.iter()
            .map(|(slot, minor)| {
                let account = self.account(slot).ok_or(LedgerError::Empty {
                    field: "chart account",
                })?;
                let magnitude =
                    i64::try_from(minor.unsigned_abs()).map_err(|_| LedgerError::AmountTooLarge)?;
                let money = Money::new(magnitude, self.currency.clone());
                Ok(if minor > 0 {
                    Line::debit(account.clone(), money)
                } else {
                    Line::credit(account.clone(), money)
                })
            })
            .collect()
    }

    /// What posted lines add up to, per slot, as the net debit of each. Lines on an account that is
    /// not in the chart are left out: they belong to an account opened by hand.
    ///
    /// ```
    /// use domain_finance::ledger::{AccountId, Chart, Currency, Net, Slot};
    ///
    /// let chart = Chart::new(
    ///     Currency::parse("USD").unwrap(),
    ///     Slot::ALL.map(|slot| (slot, AccountId::parse(slot.code()).unwrap())),
    /// )
    /// .unwrap();
    /// let net = Net::payment("cash", 700);
    /// let posted = chart.net_of(chart.lines(&net).unwrap().iter().map(|l| (&l.account, l.side, l.amount.minor)));
    /// assert_eq!(posted, net);
    /// ```
    #[must_use]
    pub fn net_of<'a>(&self, lines: impl IntoIterator<Item = (&'a AccountId, Side, i64)>) -> Net {
        let mut net = Net::new();
        for (account, side, minor) in lines {
            if let Some(slot) = self.slot_of(account) {
                match side {
                    Side::Debit => net.debit(slot, minor),
                    Side::Credit => net.credit(slot, minor),
                }
            }
        }
        net
    }
}
