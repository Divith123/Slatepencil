//! A/B parity: the Rust money functions against `packages/shared/src/money/money.ts`.
//!
//! The fixtures hold 200 deterministic seeds per function (`pnpm --filter api run parity:gen`), run through the
//! real TypeScript on Bun, whose ICU is what the legacy API formats with in production.
//! Money is whole minor units, so the epsilon is exactly zero: equal or wrong.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use domain_core::money::{
    currency_exponent, currency_symbol, format_money, parse_minor_units, parse_money,
    receipt_label, to_input_value, whole_units,
};
use serde_json::{Value, json};

const EXACT: f64 = 0.0;

fn text<'a>(input: &'a Value, key: &str) -> &'a str {
    input[key].as_str().unwrap_or_default()
}

fn minor(input: &Value) -> i64 {
    input["minor"].as_i64().unwrap_or_default()
}

#[test]
fn exponent_matches_the_legacy_for_every_currency() {
    parity_kit::run("money_exponent", EXACT, |i| {
        json!(currency_exponent(text(i, "currency")))
    })
    .unwrap();
}

#[test]
fn symbol_matches_the_legacy() {
    parity_kit::run("money_symbol", EXACT, |i| {
        json!(currency_symbol(text(i, "currency")))
    })
    .unwrap();
}

#[test]
fn format_matches_the_legacy_to_the_character() {
    parity_kit::run("money_format", EXACT, |i| {
        json!(format_money(minor(i), text(i, "currency")))
    })
    .unwrap();
}

#[test]
fn input_value_matches_the_legacy() {
    parity_kit::run("money_input_value", EXACT, |i| {
        json!(to_input_value(minor(i), text(i, "currency")))
    })
    .unwrap();
}

#[test]
fn whole_units_matches_the_legacy_bit_for_bit() {
    parity_kit::run("money_whole_units", EXACT, |i| {
        json!(whole_units(minor(i), text(i, "currency")))
    })
    .unwrap();
}

#[test]
fn receipt_label_matches_the_legacy() {
    parity_kit::run("money_receipt_label", EXACT, |i| {
        json!(receipt_label(i["number"].as_i64().unwrap_or_default()))
    })
    .unwrap();
}

#[test]
fn parse_money_matches_the_legacy() {
    parity_kit::run("money_parse", EXACT, |i| {
        json!(parse_money(text(i, "text"), text(i, "currency")))
    })
    .unwrap();
}

#[test]
fn parse_minor_units_matches_the_legacy() {
    parity_kit::run("money_parse_units", EXACT, |i| {
        json!(parse_minor_units(text(i, "text"), text(i, "currency")))
    })
    .unwrap();
}
