//! A/B parity: the loose-text readers against `legacy/src/shared/utils/loose-text.ts`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_core::loose::{Reading, parse_date, parse_email, parse_phone};
use serde_json::{Value, json};

/// `blank` is what the legacy returned for an empty field: `null` for dates, `""` for the others.
fn answer(r: Reading<String>, blank: &Value) -> Value {
    match r {
        Reading::Blank => json!({"value": blank}),
        Reading::Value(v) => json!({"value": v}),
        Reading::Unreadable => json!({"unreadable": true}),
    }
}

/// The text a field holds, as the legacy read it: a string, or a number written out, else nothing.
fn text_of(v: &Value, numbers: bool) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) if numbers => n.to_string(),
        _ => String::new(),
    }
}

#[test]
fn dates_are_read_the_same() {
    parity_kit::run("loose_parse_date", 0.0, |i| {
        let read = parse_date(&text_of(&i["value"], false), i["year"].as_i64().unwrap());
        answer(read, &Value::Null)
    })
    .unwrap();
}

#[test]
fn phone_numbers_are_read_the_same() {
    parity_kit::run("loose_parse_phone", 0.0, |i| {
        let typed = text_of(&i.get("value").cloned().unwrap_or(Value::Null), true);
        answer(parse_phone(&typed), &json!(""))
    })
    .unwrap();
}

#[test]
fn email_addresses_are_read_the_same() {
    parity_kit::run("loose_parse_email", 0.0, |i| {
        answer(parse_email(&text_of(&i["value"], false)), &json!(""))
    })
    .unwrap();
}
