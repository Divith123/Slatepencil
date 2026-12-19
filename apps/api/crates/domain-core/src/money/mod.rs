//! Money as whole minor units (cents, paise), and how people read and type it.
//!
//! The legacy `@repo/shared/money` is the behavioural reference. Differences are deliberate and
//! listed in the function docs: amounts here are `i64`, and formatting is exact integer
//! arithmetic rather than a float handed to `Intl`.
//!
//! ```
//! use domain_core::money::{format_money, parse_minor_units, receipt_label};
//!
//! assert_eq!(format_money(150_050, "USD"), "$1,500.50");
//! assert_eq!(format_money(15_005_000, "INR"), "₹1,50,050.00");
//! assert_eq!(parse_minor_units("₹ 1,00,000", "INR"), Some(10_000_000));
//! assert_eq!(receipt_label(42), "R-0042");
//! ```

mod currency;
mod currency_data;
mod format;
mod parse;

pub use currency::{currency_exponent, currency_symbol};
pub use format::{format_money, to_input_value, whole_units, write_money};
pub use parse::{parse_minor_units, parse_money};

/// The number printed on a receipt: `R-0042`.
///
/// ```
/// assert_eq!(domain_core::money::receipt_label(7), "R-0007");
/// assert_eq!(domain_core::money::receipt_label(12_345), "R-12345");
/// ```
#[must_use]
pub fn receipt_label(number: i64) -> String {
    let digits = number.to_string();
    let (sign, digits) = digits
        .strip_prefix('-')
        .map_or(("", digits.as_str()), |d| ("-", d));
    format!("R-{sign}{digits:0>4}")
}

/// The largest integer a JavaScript client can hold exactly (`Number.MAX_SAFE_INTEGER`).
///
/// The legacy API and the web app share `number` amounts, so anything beyond this is rejected on
/// the way in rather than silently rounded on the way out.
pub const MAX_SAFE_MINOR: i64 = 9_007_199_254_740_991;
