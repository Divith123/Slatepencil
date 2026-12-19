//! Turning minor units into what a person reads and what a field shows.

use super::currency::{currency_exponent, lookup};

/// `10^exponent`; exponents are at most 4 in ICU, so this never overflows `u64`.
fn scale(exponent: u32) -> u64 {
    10_u64.pow(exponent)
}

/// Groups digits the common way (`1,234,567`) or the Indian way (`12,34,567`).
fn group(digits: &str, indian: bool) -> String {
    let bytes = digits.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len + len / 2);
    for (i, byte) in bytes.iter().enumerate() {
        let from_end = len - i;
        let boundary = if indian {
            from_end == 3 || (from_end > 3 && (from_end - 3).is_multiple_of(2))
        } else {
            from_end.is_multiple_of(3)
        };
        if i > 0 && boundary {
            out.push(',');
        }
        out.push(char::from(*byte));
    }
    out
}

/// The whole part and the zero-padded fraction of `minor`, plus its sign.
fn split(minor: i64, exponent: u32) -> (bool, u64, String) {
    let abs = minor.unsigned_abs();
    let unit = scale(exponent);
    let fraction = if exponent == 0 {
        String::new()
    } else {
        format!("{:0width$}", abs % unit, width = exponent as usize)
    };
    (minor < 0, abs / unit, fraction)
}

/// `150_050` in USD as `$1,500.50`, with the decimals the currency really has.
///
/// Rupees group the Indian way (`₹1,50,050.00`); every other currency the common way. A currency
/// code that is not three letters falls back to `CODE 1500.50`, as the legacy code did.
///
/// Exact for every `i64`; the legacy float path is only exact up to about 10^15 minor units.
///
/// ```
/// use domain_core::money::format_money;
///
/// assert_eq!(format_money(150_050, "USD"), "$1,500.50");
/// assert_eq!(format_money(-150_050, "USD"), "-$1,500.50");
/// assert_eq!(format_money(1_500, "JPY"), "¥1,500");
/// assert_eq!(format_money(1_500_500, "KWD"), "KWD\u{a0}1,500.500");
/// assert_eq!(format_money(150_050, "xx"), "xx 1500.50");
/// ```
#[must_use]
pub fn format_money(minor: i64, currency: &str) -> String {
    let mut out = String::new();
    write_money(&mut out, minor, currency);
    out
}

/// Like [`format_money`], appending to `out` so a hot loop can reuse one buffer.
///
/// ```
/// use domain_core::money::write_money;
///
/// let mut line = String::from("total: ");
/// write_money(&mut line, 150_050, "USD");
/// assert_eq!(line, "total: $1,500.50");
/// ```
pub fn write_money(out: &mut String, minor: i64, currency: &str) {
    let exponent = currency_exponent(currency);
    let (negative, whole, fraction) = split(minor, exponent);
    let sign = if negative { "-" } else { "" };
    let dot = if fraction.is_empty() { "" } else { "." };
    match lookup(currency) {
        None => {
            out.push_str(currency);
            out.push(' ');
            out.push_str(sign);
            out.push_str(&whole.to_string());
            out.push_str(dot);
            out.push_str(&fraction);
        }
        Some(row) => {
            out.push_str(sign);
            out.push_str(&row.prefix);
            out.push_str(&group(&whole.to_string(), currency == "INR"));
            out.push_str(dot);
            out.push_str(&fraction);
        }
    }
}

/// The amount as it is typed into a field: `150_050` as `1500.5`, `150_000` as `1500`.
///
/// ```
/// use domain_core::money::to_input_value;
///
/// assert_eq!(to_input_value(150_050, "USD"), "1500.5");
/// assert_eq!(to_input_value(150_000, "USD"), "1500");
/// assert_eq!(to_input_value(0, "USD"), "0");
/// assert_eq!(to_input_value(-50, "USD"), "-0.5");
/// assert_eq!(to_input_value(1_500, "JPY"), "1500");
/// ```
#[must_use]
pub fn to_input_value(minor: i64, currency: &str) -> String {
    let (negative, whole, fraction) = split(minor, currency_exponent(currency));
    let sign = if negative { "-" } else { "" };
    let trimmed = fraction.trim_end_matches('0');
    if trimmed.is_empty() {
        format!("{sign}{whole}")
    } else {
        format!("{sign}{whole}.{trimmed}")
    }
}

/// An amount held in minor units, in whole currency units: `150_050` is `1500.5` in rupees.
///
/// ```
/// assert_eq!(domain_core::money::whole_units(150_050, "INR"), 1500.5);
/// ```
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn whole_units(minor: i64, currency: &str) -> f64 {
    minor as f64 / 10_f64.powi(i32::try_from(currency_exponent(currency)).unwrap_or(2))
}
