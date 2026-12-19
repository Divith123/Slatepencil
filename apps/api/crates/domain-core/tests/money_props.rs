//! Property tests: laws money must obey for every amount, not just the ones a fixture drew.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use domain_core::money::{
    MAX_SAFE_MINOR, currency_exponent, format_money, parse_minor_units, parse_money, to_input_value,
};
use proptest::prelude::*;

const CURRENCIES: [&str; 6] = ["USD", "INR", "JPY", "KWD", "EUR", "CLF"];

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    /// What a field shows can be typed back in and means the same amount.
    #[test]
    fn input_value_round_trips(minor in 0..=MAX_SAFE_MINOR, c in 0..CURRENCIES.len()) {
        let currency = CURRENCIES[c];
        let shown = to_input_value(minor, currency);
        prop_assert_eq!(parse_money(&shown, currency), Some(minor));
    }

    /// The spreadsheet reader accepts everything the field reader does.
    #[test]
    fn spreadsheet_reader_accepts_field_text(minor in 0..=MAX_SAFE_MINOR, c in 0..CURRENCIES.len()) {
        let currency = CURRENCIES[c];
        let shown = to_input_value(minor, currency);
        prop_assert_eq!(parse_minor_units(&shown, currency), Some(minor));
    }

    /// A formatted amount holds exactly the digits of the amount, plus separators and a sign.
    #[test]
    fn formatted_digits_are_the_amount(minor in -MAX_SAFE_MINOR..=MAX_SAFE_MINOR, c in 0..CURRENCIES.len()) {
        let currency = CURRENCIES[c];
        let text = format_money(minor, currency);
        let digits: String = text.chars().rev().take_while(|ch| ch.is_ascii_digit() || *ch == ',' || *ch == '.')
            .collect::<Vec<_>>().into_iter().rev().filter(char::is_ascii_digit).collect();
        let exponent = currency_exponent(currency) as usize;
        let expected = format!("{:0width$}", minor.unsigned_abs(), width = exponent + 1);
        prop_assert_eq!(digits, expected);
        prop_assert_eq!(text.starts_with('-'), minor < 0);
    }

    /// Nothing panics, whatever is typed.
    #[test]
    fn parsing_never_panics(text in ".{0,40}", c in 0..CURRENCIES.len()) {
        let _ = parse_money(&text, CURRENCIES[c]);
        let _ = parse_minor_units(&text, CURRENCIES[c]);
    }
}

#[test]
fn amounts_beyond_what_a_browser_holds_are_refused() {
    assert_eq!(parse_money("90071992547409.92", "USD"), None);
    assert_eq!(
        parse_money("90071992547409.91", "USD"),
        Some(MAX_SAFE_MINOR)
    );
}
