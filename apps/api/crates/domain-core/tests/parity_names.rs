//! A/B parity: name parsing, display and ordering against `legacy/src/shared/utils/names.ts`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use std::cmp::Ordering;

use domain_core::names::{compare_names, full_name, parse_names, person_key, split_names};
use serde_json::{Value, json};

#[test]
fn ordering_matches_the_legacy_collation() {
    parity_kit::run("names_compare", 0.0, |i| {
        json!(
            match compare_names(i["a"].as_str().unwrap(), i["b"].as_str().unwrap()) {
                Ordering::Less => -1,
                Ordering::Equal => 0,
                Ordering::Greater => 1,
            }
        )
    })
    .unwrap();
}

#[test]
fn parsing_matches() {
    parity_kit::run("names_parse", 0.0, |i| {
        let max = usize::try_from(i["max"].as_u64().unwrap()).unwrap();
        let owned: Vec<String>;
        let items: Vec<&str> = match &i["input"] {
            Value::String(text) => split_names(text),
            Value::Array(list) => {
                owned = list
                    .iter()
                    .filter_map(|v| v.as_str().map(str::to_owned))
                    .collect();
                owned.iter().map(String::as_str).collect()
            }
            _ => Vec::new(),
        };
        let parsed = parse_names(&items, max);
        json!({"names": parsed.names, "tooLong": parsed.too_long})
    })
    .unwrap();
}

#[test]
fn people_are_keyed_and_shown_the_same() {
    parity_kit::run("names_person", 0.0, |i| {
        let (first, last) = (i["first"].as_str().unwrap(), i["last"].as_str());
        json!({"key": person_key(first, last.unwrap_or_default()), "full": full_name(first, last)})
    })
    .unwrap();
}
