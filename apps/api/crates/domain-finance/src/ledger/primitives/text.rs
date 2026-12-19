//! The text rules the ledger applies to its free-form fields. The database repeats them in CHECK
//! constraints, so a value that passes here is a value the table accepts.

use crate::ledger::LedgerError;

/// Free text for people: at most `max` characters and no control characters. May be empty.
pub(in crate::ledger) fn note(
    field: &'static str,
    value: &str,
    max: usize,
) -> Result<(), LedgerError> {
    if value.chars().count() > max {
        return Err(LedgerError::TooLong { field, max });
    }
    if value.chars().any(char::is_control) {
        return Err(LedgerError::BadCharacter { field });
    }
    Ok(())
}

/// A name for a program: 1 to `max` of `A-Z a-z 0-9 . _ : -`.
pub(in crate::ledger) fn token(
    field: &'static str,
    value: &str,
    max: usize,
) -> Result<(), LedgerError> {
    if value.is_empty() {
        return Err(LedgerError::Empty { field });
    }
    if value.len() > max {
        return Err(LedgerError::TooLong { field, max });
    }
    if !value
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b':' | b'-'))
    {
        return Err(LedgerError::BadCharacter { field });
    }
    Ok(())
}

/// An identifier somebody else chose (a payment provider's event id): 1 to `max` visible ASCII
/// characters, no spaces.
pub(in crate::ledger) fn graphic(
    field: &'static str,
    value: &str,
    max: usize,
) -> Result<(), LedgerError> {
    if value.is_empty() {
        return Err(LedgerError::Empty { field });
    }
    if value.len() > max {
        return Err(LedgerError::TooLong { field, max });
    }
    if !value.bytes().all(|b| b.is_ascii_graphic()) {
        return Err(LedgerError::BadCharacter { field });
    }
    Ok(())
}

/// A label a person reads: 1 to `max` characters, something other than spaces, no control
/// characters.
pub(in crate::ledger) fn label(
    field: &'static str,
    value: &str,
    max: usize,
) -> Result<(), LedgerError> {
    if value.trim().is_empty() {
        return Err(LedgerError::Empty { field });
    }
    note(field, value, max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_rule_names_the_field_it_refused() {
        assert_eq!(
            token("actor", "", 8),
            Err(LedgerError::Empty { field: "actor" })
        );
        assert_eq!(
            token("actor", "abcdefghi", 8),
            Err(LedgerError::TooLong {
                field: "actor",
                max: 8
            })
        );
        assert_eq!(
            token("actor", "a b", 8),
            Err(LedgerError::BadCharacter { field: "actor" })
        );
        assert!(token("actor", "a.b_c:d-1", 16).is_ok());
        assert!(graphic("event id", "evt_1/Nx#9", 16).is_ok());
        assert_eq!(
            graphic("event id", "evt 1", 16),
            Err(LedgerError::BadCharacter { field: "event id" })
        );
        assert_eq!(
            label("name", "   ", 8),
            Err(LedgerError::Empty { field: "name" })
        );
        assert_eq!(
            note("memo", "tab\there", 20),
            Err(LedgerError::BadCharacter { field: "memo" })
        );
        assert!(note("memo", "", 20).is_ok());
        assert!(note("memo", "ünïcode ✓", 9).is_ok());
        assert!(note("memo", "ünïcode ✓", 8).is_err());
    }
}
