//! A/B parity: the cards' bodies and query strings against the legacy validation pipe, which
//! `parity/gen/cards-dto.ts` ran on 1500 seeded inputs (wrong types, long and emoji text, odd
//! numbers, dates and clock times, zone lists of every shape, bodies that are not objects, the page
//! and search parameters every list shares).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::cards::input::{
    access_body, cards_query, holders_query, issue_body, log_query, print_body, retired_query,
    scans_query, template_body, verify_body, withdraw_body, zone_body,
};
use serde_json::{Value, json};

#[test]
fn bodies_and_queries_are_accepted_and_refused_like_the_legacy_pipe() {
    parity_kit::run("cards_dto", 0.0, |i| {
        let body = i.get("body").unwrap_or(&Value::Null);
        let checked = match i["dto"].as_str().unwrap() {
            "issue" => issue_body(body),
            "withdraw" => withdraw_body(body),
            "access" => access_body(body),
            "print" => print_body(body),
            "template" => template_body(body),
            "zone" => zone_body(body),
            "verify" => verify_body(body),
            "holders" => holders_query(body),
            "cards" => cards_query(body),
            "retired" => retired_query(body),
            "log" => log_query(body),
            _ => scans_query(body),
        };
        match checked {
            Ok(kept) => json!({"ok": kept.into_value()}),
            Err(error) => json!({"err": Value::String(error.problem("t").detail)}),
        }
    })
    .unwrap();
}
