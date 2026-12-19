//! The labels and amounts a payroll body carries, and how a person's name is written on a slip.

use domain_core::text::collapse_spaces;

/// Why a label was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum LabelError {
    /// Nothing but spaces.
    #[error("Give the line a name.")]
    Empty,
    /// Longer than the line allows.
    #[error("Keep the name within {0} characters.")]
    TooLong(usize),
}

/// A short label a payslip or list shows, kept to one line: runs of spaces become one and the ends
/// are trimmed. The length is counted in UTF-16 units, as the legacy counted it.
///
/// # Errors
///
/// [`LabelError`] for an empty label or one longer than `max`.
///
/// ```
/// use domain_finance::payroll::{LabelError, parse_label};
///
/// assert_eq!(parse_label("  House   rent ", 60).unwrap(), "House rent");
/// assert_eq!(parse_label("   ", 60), Err(LabelError::Empty));
/// assert_eq!(parse_label(&"x".repeat(61), 60), Err(LabelError::TooLong(60)));
/// ```
pub fn parse_label(raw: &str, max: usize) -> Result<String, LabelError> {
    let label = collapse_spaces(raw);
    if label.is_empty() {
        return Err(LabelError::Empty);
    }
    if label.encode_utf16().count() > max {
        return Err(LabelError::TooLong(max));
    }
    Ok(label)
}

/// A claim or line amount that is not a positive whole number.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("Give {what} as a whole amount.")]
pub struct AmountError {
    what: String,
}

/// A positive whole amount of money in minor units; anything else is refused. `what` completes the
/// sentence ("the claim").
///
/// # Errors
///
/// [`AmountError`] for zero, a negative, a fraction or `NaN`.
///
/// ```
/// use domain_finance::payroll::parse_amount;
///
/// assert_eq!(parse_amount(2_500.0, "the claim"), Ok(2_500));
/// assert_eq!(parse_amount(0.0, "the claim").unwrap_err().to_string(), "Give the claim as a whole amount.");
/// assert!(parse_amount(2.5, "the claim").is_err());
/// ```
pub fn parse_amount(raw: f64, what: &str) -> Result<i64, AmountError> {
    #[allow(clippy::cast_possible_truncation)] // checked to be whole and below 2^53 first
    if raw.is_finite() && raw.fract() == 0.0 && raw > 0.0 && raw < 9.0e15 {
        Ok(raw as i64)
    } else {
        Err(AmountError {
            what: what.to_owned(),
        })
    }
}

/// A member of staff's name for a row or a list: `Alex Rivera`.
///
/// ```
/// use domain_finance::payroll::staff_name;
///
/// assert_eq!(staff_name("Nila", "Menon"), "Nila Menon");
/// assert_eq!(staff_name(" Nila ", ""), "Nila");
/// ```
#[must_use]
pub fn staff_name(first_name: &str, last_name: &str) -> String {
    collapse_spaces(&format!("{first_name} {last_name}"))
}
