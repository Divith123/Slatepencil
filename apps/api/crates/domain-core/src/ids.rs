//! Typed identifiers.
//!
//! Every row in the database is keyed by an opaque `text` id (a UUID for rows this system makes,
//! another shape for accounts the sign-in library makes). Wrapping each kind in its own type means
//! a workspace id can never be handed to a function that wants a student id, which is the mistake
//! cross-tenant leaks are made of.
//!
//! ```
//! use domain_core::ids::{StudentId, WorkspaceId};
//!
//! let workspace: WorkspaceId = "3f2c1a9e-0000-4000-8000-000000000001".parse().unwrap();
//! let student = StudentId::new("stu_1".to_owned()).unwrap();
//! assert_eq!(workspace.as_str(), "3f2c1a9e-0000-4000-8000-000000000001");
//! assert_eq!(student.to_string(), "stu_1");
//! assert!("".parse::<StudentId>().is_err());
//! assert!("has space".parse::<StudentId>().is_err());
//! ```

use std::{fmt, str::FromStr};

use serde::{Deserialize, Deserializer, Serialize};

/// The longest id any table stores.
pub const MAX_ID_LEN: usize = 128;

/// Why a string is not an id.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum IdError {
    /// The id was empty.
    #[error("an id cannot be empty")]
    Empty,
    /// The id was longer than [`MAX_ID_LEN`].
    #[error("an id cannot be longer than {MAX_ID_LEN} characters")]
    TooLong,
    /// The id held a character outside `A-Z a-z 0-9 - _ . :`.
    #[error("an id may only hold letters, digits and - _ . :")]
    BadCharacter,
}

fn check(text: &str) -> Result<(), IdError> {
    if text.is_empty() {
        return Err(IdError::Empty);
    }
    if text.len() > MAX_ID_LEN {
        return Err(IdError::TooLong);
    }
    if !text
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b':'))
    {
        return Err(IdError::BadCharacter);
    }
    Ok(())
}

macro_rules! id_type {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            /// Wraps `value` after checking it is a well-formed id.
            ///
            /// # Errors
            ///
            /// [`IdError`] when it is empty, too long or holds a forbidden character.
            pub fn new(value: String) -> Result<Self, IdError> {
                check(&value)?;
                Ok(Self(value))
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

        impl FromStr for $name {
            type Err = IdError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Self::new(s.to_owned())
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let text = String::deserialize(deserializer)?;
                Self::new(text).map_err(serde::de::Error::custom)
            }
        }
    };
}

id_type!(
    /// An institution's workspace: the tenant every row belongs to.
    WorkspaceId
);
id_type!(
    /// A signed-in account (the sign-in library's `user.id`).
    UserId
);
id_type!(
    /// An account's membership in one workspace (`workspace_member.id`).
    MemberId
);
id_type!(
    /// A student record.
    StudentId
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_each_way_an_id_can_be_wrong() {
        assert_eq!("".parse::<WorkspaceId>(), Err(IdError::Empty));
        assert_eq!(
            "x".repeat(MAX_ID_LEN + 1).parse::<UserId>(),
            Err(IdError::TooLong)
        );
        assert_eq!("a b".parse::<MemberId>(), Err(IdError::BadCharacter));
        assert_eq!("a/b".parse::<StudentId>(), Err(IdError::BadCharacter));
        assert!("x".repeat(MAX_ID_LEN).parse::<UserId>().is_ok());
    }

    #[test]
    fn serialises_as_a_bare_string_and_validates_on_the_way_in() {
        let id: UserId = "u_1".parse().unwrap();
        assert_eq!(serde_json::to_string(&id).unwrap(), "\"u_1\"");
        assert_eq!(serde_json::from_str::<UserId>("\"u_1\"").unwrap(), id);
        assert!(serde_json::from_str::<UserId>("\"u 1\"").is_err());
        assert!(serde_json::from_str::<UserId>("5").is_err());
    }

    #[test]
    fn different_kinds_do_not_mix() {
        // Compile-time property: `WorkspaceId` and `StudentId` are distinct types, so this only
        // documents that the same text is a valid id of either kind.
        assert_eq!("a".parse::<WorkspaceId>().unwrap().as_str(), "a");
        assert_eq!("a".parse::<StudentId>().unwrap().as_str(), "a");
    }

    #[test]
    fn displays_as_the_bare_id() {
        assert_eq!(format!("{}", "m_1".parse::<MemberId>().unwrap()), "m_1");
    }
}
