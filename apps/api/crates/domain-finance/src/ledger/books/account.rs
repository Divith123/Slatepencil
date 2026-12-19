//! The chart of accounts: what an account is called, what it is for and which side it grows on.

use domain_core::ids::WorkspaceId;

use crate::ledger::{AccountId, Currency, LedgerError, Side, primitives::text};

/// The longest account code.
pub const MAX_CODE: usize = 32;
/// The longest account name.
pub const MAX_NAME: usize = 120;

/// What an account stands for. It decides which side is its normal one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AccountKind {
    /// What the institution owns or is owed (cash, fees receivable). Grows with debits.
    Asset,
    /// What it owes (refunds payable, wallet balances held). Grows with credits.
    Liability,
    /// What is left for the owners. Grows with credits.
    Equity,
    /// What it earned (tuition). Grows with credits.
    Income,
    /// What it spent (salaries). Grows with debits.
    Expense,
}

impl AccountKind {
    /// The side on which an account of this kind increases.
    ///
    /// ```
    /// use domain_finance::ledger::{AccountKind, Side};
    ///
    /// assert_eq!(AccountKind::Asset.normal_side(), Side::Debit);
    /// assert_eq!(AccountKind::Expense.normal_side(), Side::Debit);
    /// assert_eq!(AccountKind::Liability.normal_side(), Side::Credit);
    /// assert_eq!(AccountKind::Income.normal_side(), Side::Credit);
    /// assert_eq!(AccountKind::Equity.normal_side(), Side::Credit);
    /// ```
    #[must_use]
    pub const fn normal_side(self) -> Side {
        match self {
            Self::Asset | Self::Expense => Side::Debit,
            Self::Liability | Self::Equity | Self::Income => Side::Credit,
        }
    }

    /// The word the database stores.
    ///
    /// ```
    /// use domain_finance::ledger::AccountKind;
    ///
    /// assert_eq!(AccountKind::Income.as_str(), "income");
    /// ```
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Asset => "asset",
            Self::Liability => "liability",
            Self::Equity => "equity",
            Self::Income => "income",
            Self::Expense => "expense",
        }
    }

    /// Reads the word the database stores.
    ///
    /// ```
    /// use domain_finance::ledger::AccountKind;
    ///
    /// assert_eq!(AccountKind::parse("liability"), Some(AccountKind::Liability));
    /// assert_eq!(AccountKind::parse("Liability"), None);
    /// ```
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        [
            Self::Asset,
            Self::Liability,
            Self::Equity,
            Self::Income,
            Self::Expense,
        ]
        .into_iter()
        .find(|kind| kind.as_str() == word)
    }
}

/// An account as the chart of accounts holds it. An account has one currency for life: every
/// line posted to it is in that currency.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    /// The account.
    pub id: AccountId,
    /// The institution whose chart it belongs to.
    pub workspace_id: WorkspaceId,
    /// The short code people know it by (`1100`), unique within the institution.
    pub code: String,
    /// What it is called.
    pub name: String,
    /// What it stands for.
    pub kind: AccountKind,
    /// The currency of everything posted to it.
    pub currency: Currency,
}

impl Account {
    /// Checks the text fields.
    ///
    /// ```
    /// use domain_core::ids::WorkspaceId;
    /// use domain_finance::ledger::{Account, AccountId, AccountKind, Currency};
    ///
    /// let mut cash = Account {
    ///     id: AccountId::parse("acct-cash").unwrap(),
    ///     workspace_id: WorkspaceId::new("w-1".to_owned()).unwrap(),
    ///     code: "1000".to_owned(),
    ///     name: "Cash at bank".to_owned(),
    ///     kind: AccountKind::Asset,
    ///     currency: Currency::parse("USD").unwrap(),
    /// };
    /// assert!(cash.check().is_ok());
    /// cash.code = "10 00".to_owned();
    /// assert!(cash.check().is_err());
    /// ```
    ///
    /// # Errors
    ///
    /// [`LedgerError`] naming the field whose text is empty, too long or holds a forbidden
    /// character.
    pub fn check(&self) -> Result<(), LedgerError> {
        text::token("account code", &self.code, MAX_CODE)?;
        text::label("account name", &self.name, MAX_NAME)
    }
}
