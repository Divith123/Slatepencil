//! A/B parity: the canteen's bodies and query strings against the legacy validation pipe, which
//! `parity/gen/canteen-dto.ts` ran on 1500 seeded inputs (wrong types, long and emoji text, odd
//! numbers, lists and nested lines of every shape, bodies that are not objects, the page and
//! search parameters every list shares).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::canteen::{
    request::input::{
        adjust_body, day_query, ledger_query, limit_body, log_query, lookup_query, order_body,
        orders_query, refund_body, topup_body, wallets_query,
    },
    request::menu_input::{
        diet_body, diets_query, enrol_body, enrolments_query, item_body, items_query, plan_body,
    },
};
use serde_json::{Value, json};

#[test]
fn bodies_and_queries_are_accepted_and_refused_like_the_legacy_pipe() {
    parity_kit::run("canteen_dto", 0.0, |i| {
        let body = i.get("body").unwrap_or(&Value::Null);
        let checked = match i["dto"].as_str().unwrap() {
            "order" => order_body(body),
            "topup" => topup_body(body),
            "refund" => refund_body(body),
            "adjust" => adjust_body(body),
            "limit" => limit_body(body),
            "item" => item_body(body),
            "plan" => plan_body(body),
            "enrol" => enrol_body(body),
            "diet" => diet_body(body),
            "lookup" => lookup_query(body),
            "orders" => orders_query(body),
            "wallets" => wallets_query(body),
            "ledger" => ledger_query(body),
            "log" => log_query(body),
            "day" => day_query(body),
            "items" => items_query(body),
            "enrolments" => enrolments_query(body),
            _ => diets_query(body),
        };
        match checked {
            Ok(kept) => json!({"ok": kept.into_value()}),
            Err(error) => json!({"err": Value::String(error.problem("t").detail)}),
        }
    })
    .unwrap();
}
