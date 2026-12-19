//! Reading what was typed into a field, or a spreadsheet cell, into minor units.

use std::sync::LazyLock;

use regex::Regex;

use super::{MAX_SAFE_MINOR, currency::currency_exponent};
use crate::text::is_js_space;

/// A leading run of Unicode currency symbols (`\p{Sc}`), for example `₹` or `US$`'s `$`.
static CURRENCY_SIGN: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\p{Sc}+").ok());

fn strip_spaces_and_commas(text: &str) -> String {
    text.chars()
        .filter(|&c| c != ',' && !is_js_space(c))
        .collect()
}

/// Reads what was typed into a field (`1500`, `1,500.50`, ` 1500.5 `) into minor units, or `None`
/// when it is not an amount: empty, negative, letters, more decimals than the currency has, or too
/// large for a JavaScript client to hold exactly.
///
/// ```
/// use domain_core::money::parse_money;
///
/// assert_eq!(parse_money("1,500.50", "USD"), Some(150_050));
/// assert_eq!(parse_money(" 1500.5 ", "USD"), Some(150_050));
/// assert_eq!(parse_money("1500", "JPY"), Some(1_500));
/// assert_eq!(parse_money("1500.5", "JPY"), None);
/// assert_eq!(parse_money("-5", "USD"), None);
/// assert_eq!(parse_money("12.345", "USD"), None);
/// ```
#[must_use]
pub fn parse_money(text: &str, currency: &str) -> Option<i64> {
    let exponent = currency_exponent(currency) as usize;
    let clean = strip_spaces_and_commas(text);
    let (whole, fraction) = match clean.split_once('.') {
        Some((whole, fraction)) => (whole, fraction),
        None => (clean.as_str(), ""),
    };
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if whole.is_empty() || !digits(whole) || !digits(fraction) || fraction.len() > exponent {
        return None;
    }
    let padded = format!("{whole}{fraction:0<exponent$}");
    let minor: i128 = padded.parse().ok()?;
    i64::try_from(minor).ok().filter(|&m| m <= MAX_SAFE_MINOR)
}

/// Reads an amount out of a spreadsheet row (`1500`, `1,500.50`, `₹ 1,00,000`, `INR 2000`) into
/// minor units. `None` when it is not an amount. A currency sign, spaces, thousands separators and
/// a three-letter code are ignored, because exports write them whether the header says so or not.
///
/// ```
/// use domain_core::money::parse_minor_units;
///
/// assert_eq!(parse_minor_units("₹ 1,00,000", "INR"), Some(10_000_000));
/// assert_eq!(parse_minor_units("INR 2000", "INR"), Some(200_000));
/// assert_eq!(parse_minor_units("abc", "INR"), None);
/// ```
#[must_use]
pub fn parse_minor_units(input: &str, currency: &str) -> Option<i64> {
    let spaced = strip_spaces_and_commas(input);
    let without_sign = CURRENCY_SIGN
        .as_ref()
        .and_then(|re| re.find(&spaced))
        .map_or(spaced.as_str(), |m| {
            spaced.get(m.end()..).unwrap_or_default()
        });
    let bytes = without_sign.as_bytes();
    let has_code = bytes.len() > 3
        && bytes.iter().take(3).all(u8::is_ascii_alphabetic)
        && bytes.get(3).is_some_and(u8::is_ascii_digit);
    let rest = if has_code {
        without_sign.get(3..).unwrap_or_default()
    } else {
        without_sign
    };
    parse_money(rest, currency)
}
