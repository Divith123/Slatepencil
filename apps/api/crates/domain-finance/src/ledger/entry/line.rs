//! One line of a journal entry: an amount moved into or out of one account.

use domain_core::money::MAX_SAFE_MINOR;

use crate::ledger::{AccountId, LedgerError, MAX_MEMO, Money, primitives::text};

/// Which column of the books an amount goes in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Side {
    /// The left column.
    Debit,
    /// The right column.
    Credit,
}

impl Side {
    /// The other column.
    ///
    /// ```
    /// use domain_finance::ledger::Side;
    ///
    /// assert_eq!(Side::Debit.opposite(), Side::Credit);
    /// assert_eq!(Side::Credit.opposite(), Side::Debit);
    /// ```
    #[must_use]
    pub const fn opposite(self) -> Self {
        match self {
            Self::Debit => Self::Credit,
            Self::Credit => Self::Debit,
        }
    }

    /// The word used in fingerprints and in JSON.
    ///
    /// ```
    /// use domain_finance::ledger::Side;
    ///
    /// assert_eq!(Side::Debit.as_str(), "debit");
    /// assert_eq!(Side::Credit.as_str(), "credit");
    /// ```
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Debit => "debit",
            Self::Credit => "credit",
        }
    }
}

/// An amount on one side of one account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// The account it moves.
    pub account: AccountId,
    /// The column it goes in.
    pub side: Side,
    /// How much, in the account's currency. Must be above zero.
    pub amount: Money,
    /// An optional note for this line.
    pub memo: Option<String>,
}

impl Line {
    /// A debit.
    ///
    /// ```
    /// use domain_finance::ledger::{AccountId, Currency, Line, Money, Side};
    ///
    /// let usd = Currency::parse("USD").unwrap();
    /// let line = Line::debit(AccountId::parse("cash").unwrap(), Money::new(500, usd));
    /// assert_eq!((line.side, line.amount.minor), (Side::Debit, 500));
    /// ```
    #[must_use]
    pub const fn debit(account: AccountId, amount: Money) -> Self {
        Self {
            account,
            side: Side::Debit,
            amount,
            memo: None,
        }
    }

    /// A credit.
    ///
    /// ```
    /// use domain_finance::ledger::{AccountId, Currency, Line, Money, Side};
    ///
    /// let usd = Currency::parse("USD").unwrap();
    /// let line = Line::credit(AccountId::parse("tuition").unwrap(), Money::new(500, usd));
    /// assert_eq!(line.side, Side::Credit);
    /// ```
    #[must_use]
    pub const fn credit(account: AccountId, amount: Money) -> Self {
        Self {
            account,
            side: Side::Credit,
            amount,
            memo: None,
        }
    }

    /// The same line with a note.
    ///
    /// ```
    /// use domain_finance::ledger::{AccountId, Currency, Line, Money};
    ///
    /// let usd = Currency::parse("USD").unwrap();
    /// let line = Line::credit(AccountId::parse("tuition").unwrap(), Money::new(500, usd))
    ///     .with_memo("Term 1");
    /// assert_eq!(line.memo.as_deref(), Some("Term 1"));
    /// ```
    #[must_use]
    pub fn with_memo(mut self, memo: impl Into<String>) -> Self {
        self.memo = Some(memo.into());
        self
    }

    /// The rules for one line: an amount above zero and within [`MAX_SAFE_MINOR`], and a note the
    /// database will store.
    ///
    /// ```
    /// use domain_finance::ledger::{AccountId, Currency, Line, LedgerError, Money};
    ///
    /// let usd = Currency::parse("USD").unwrap();
    /// let account = AccountId::parse("cash").unwrap();
    /// assert!(Line::debit(account.clone(), Money::new(1, usd.clone())).check().is_ok());
    /// assert_eq!(
    ///     Line::debit(account.clone(), Money::new(0, usd.clone())).check(),
    ///     Err(LedgerError::AmountNotPositive)
    /// );
    /// assert_eq!(
    ///     Line::debit(account.clone(), Money::new(-5, usd.clone())).check(),
    ///     Err(LedgerError::AmountNotPositive)
    /// );
    /// assert_eq!(
    ///     Line::debit(account, Money::new(i64::MAX, usd)).check(),
    ///     Err(LedgerError::AmountTooLarge)
    /// );
    /// ```
    ///
    /// # Errors
    ///
    /// [`LedgerError::AmountNotPositive`], [`LedgerError::AmountTooLarge`] or a note error.
    pub fn check(&self) -> Result<(), LedgerError> {
        if self.amount.minor <= 0 {
            return Err(LedgerError::AmountNotPositive);
        }
        if self.amount.minor > MAX_SAFE_MINOR {
            return Err(LedgerError::AmountTooLarge);
        }
        if let Some(memo) = &self.memo {
            text::note("line memo", memo, MAX_MEMO)?;
        }
        Ok(())
    }
}
