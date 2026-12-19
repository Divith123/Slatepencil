//! Money for the ledger: whole minor units in one currency.

use std::fmt;

use crate::ledger::LedgerError;

/// An ISO 4217 style code: exactly three capital ASCII letters.
///
/// The ledger never converts between currencies, so it does not need to know which codes exist;
/// it only refuses shapes that cannot be a code (`usd`, `US`, `US$`). The database repeats the
/// check.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Currency(String);

impl Currency {
    /// Accepts three capital letters.
    ///
    /// ```
    /// use domain_finance::ledger::Currency;
    ///
    /// assert_eq!(Currency::parse("INR").unwrap().as_str(), "INR");
    /// assert!(Currency::parse("inr").is_err());
    /// assert!(Currency::parse("INRR").is_err());
    /// assert!(Currency::parse("").is_err());
    /// ```
    ///
    /// # Errors
    ///
    /// [`LedgerError::BadCurrency`] for anything else.
    pub fn parse(code: &str) -> Result<Self, LedgerError> {
        if code.len() == 3 && code.bytes().all(|b| b.is_ascii_uppercase()) {
            Ok(Self(code.to_owned()))
        } else {
            Err(LedgerError::BadCurrency)
        }
    }

    /// The code.
    ///
    /// ```
    /// use domain_finance::ledger::Currency;
    ///
    /// assert_eq!(Currency::parse("USD").unwrap().as_str(), "USD");
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A whole number of minor units (cents, paise) of one currency. Never a float.
///
/// The type holds any `i64`; what an amount may be is decided where it is used: a journal line
/// must be above zero and at most [`MAX_SAFE_MINOR`](crate::ledger::MAX_SAFE_MINOR).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Money {
    /// Minor units.
    pub minor: i64,
    /// The currency the units are of.
    pub currency: Currency,
}

impl Money {
    /// An amount of `minor` units of `currency`.
    ///
    /// ```
    /// use domain_finance::ledger::{Currency, Money};
    ///
    /// let fee = Money::new(150_050, Currency::parse("USD").unwrap());
    /// assert_eq!((fee.minor, fee.currency.as_str()), (150_050, "USD"));
    /// ```
    #[must_use]
    pub const fn new(minor: i64, currency: Currency) -> Self {
        Self { minor, currency }
    }
}
