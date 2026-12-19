//! Why a ledger rule refused something.

use domain_core::money::MAX_SAFE_MINOR;

use super::{Currency, MAX_LINES, MIN_LINES};

/// A rule of the ledger that the input broke.
///
/// Every variant has a stable [`code`](LedgerError::code) for programs and a sentence for people.
/// The API answers all of them with a 400: amounts are computed on the server, so the person
/// never typed a wrong one, but the screen still needs words.
///
/// ```
/// use domain_finance::ledger::{check_balanced, LedgerError};
///
/// let error = check_balanced(&[]).unwrap_err();
/// assert_eq!(error, LedgerError::TooFewLines { count: 0 });
/// assert_eq!(error.code(), "ledger-too-few-lines");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LedgerError {
    /// A required text was empty.
    #[error("{field} is required")]
    Empty {
        /// Which field.
        field: &'static str,
    },
    /// A text was longer than the ledger stores.
    #[error("{field} is longer than {max} characters")]
    TooLong {
        /// Which field.
        field: &'static str,
        /// The most characters it may hold.
        max: usize,
    },
    /// A text held a character the ledger does not accept in that field.
    #[error("{field} holds a character that is not allowed")]
    BadCharacter {
        /// Which field.
        field: &'static str,
    },
    /// A currency was not three capital letters.
    #[error("a currency is three capital letters, like USD")]
    BadCurrency,
    /// The ledger date was not a real day written `YYYY-MM-DD`.
    #[error("the ledger date must be a real day written YYYY-MM-DD")]
    BadDate,
    /// The idempotency key was not 8 to 64 of `A-Z a-z 0-9 . _ : -`.
    #[error("the request id is not in a usable form")]
    BadKey,
    /// A line's amount was zero or negative.
    #[error("every line needs an amount above zero")]
    AmountNotPositive,
    /// A line's amount was larger than a JavaScript client can hold exactly.
    #[error("an amount cannot be larger than {MAX_SAFE_MINOR} minor units")]
    AmountTooLarge,
    /// An entry had fewer lines than double entry needs.
    #[error("an entry needs at least {MIN_LINES} lines, this one has {count}")]
    TooFewLines {
        /// How many it had.
        count: usize,
    },
    /// An entry had more lines than one entry may carry.
    #[error("an entry can have at most {MAX_LINES} lines, this one has {count}")]
    TooManyLines {
        /// How many it had.
        count: usize,
    },
    /// In one currency the debits and the credits were not equal.
    #[error("the {currency} lines do not balance: debits {debit}, credits {credit}")]
    Unbalanced {
        /// The currency that does not balance.
        currency: Currency,
        /// Its debits, in minor units.
        debit: i64,
        /// Its credits, in minor units.
        credit: i64,
    },
    /// A total no longer fits in 64 bits.
    #[error("a total is too large to add up")]
    Overflow,
    /// A total read from storage was negative.
    #[error("a stored total cannot be negative")]
    NegativeTotal,
    /// An entry named itself as the entry it corrects.
    #[error("an entry cannot correct itself")]
    SelfReversal,
    /// A correction was asked for on an entry that is itself a correction.
    #[error("a correction cannot be corrected again; post a new entry instead")]
    ReversalOfReversal,
}

impl LedgerError {
    /// The stable code programs switch on.
    ///
    /// ```
    /// use domain_finance::ledger::LedgerError;
    ///
    /// assert_eq!(LedgerError::BadCurrency.code(), "ledger-bad-currency");
    /// assert_eq!(LedgerError::Overflow.code(), "ledger-overflow");
    /// ```
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Empty { .. } => "ledger-empty",
            Self::TooLong { .. } => "ledger-too-long",
            Self::BadCharacter { .. } => "ledger-bad-character",
            Self::BadCurrency => "ledger-bad-currency",
            Self::BadDate => "ledger-bad-date",
            Self::BadKey => "ledger-bad-key",
            Self::AmountNotPositive => "ledger-amount-not-positive",
            Self::AmountTooLarge => "ledger-amount-too-large",
            Self::TooFewLines { .. } => "ledger-too-few-lines",
            Self::TooManyLines { .. } => "ledger-too-many-lines",
            Self::Unbalanced { .. } => "ledger-unbalanced",
            Self::Overflow => "ledger-overflow",
            Self::NegativeTotal => "ledger-negative-total",
            Self::SelfReversal => "ledger-self-reversal",
            Self::ReversalOfReversal => "ledger-reversal-of-reversal",
        }
    }
}
