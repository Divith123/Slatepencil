//! Identifiers of ledger rows. Same alphabet and length as `domain_core::ids`, so an id that is
//! valid there is valid here; the typed ids there only cover the kinds that exist today.

use std::fmt;

use domain_core::ids::MAX_ID_LEN;

use crate::ledger::{LedgerError, primitives::text};

macro_rules! ledger_id {
    ($(#[$meta:meta])* $name:ident, $field:literal) => {
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl $name {
            /// Wraps `value` after checking it is a well-formed id: 1 to 128 of
            /// `A-Z a-z 0-9 . _ : -`.
            ///
            /// # Errors
            ///
            /// [`LedgerError`] naming the field when it is empty, too long or holds another
            /// character.
            pub fn parse(value: &str) -> Result<Self, LedgerError> {
                text::token($field, value, MAX_ID_LEN)?;
                Ok(Self(value.to_owned()))
            }

            /// The id as the database stores it.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

ledger_id!(
    /// An account of the chart of accounts.
    ///
    /// ```
    /// use domain_finance::ledger::AccountId;
    ///
    /// assert_eq!(AccountId::parse("acct-cash").unwrap().as_str(), "acct-cash");
    /// assert!(AccountId::parse("").is_err());
    /// assert!(AccountId::parse("has space").is_err());
    /// ```
    AccountId,
    "account id"
);

ledger_id!(
    /// A posted (or about to be posted) journal entry.
    ///
    /// ```
    /// use domain_finance::ledger::JournalId;
    ///
    /// assert_eq!(JournalId::parse("j-0001").unwrap().to_string(), "j-0001");
    /// assert!(JournalId::parse(&"x".repeat(129)).is_err());
    /// ```
    JournalId,
    "journal id"
);
