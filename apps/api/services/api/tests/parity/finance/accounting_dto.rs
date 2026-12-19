//! A/B parity: the accounting routes' query strings against the legacy validation pipe, which
//! `parity/gen/accounting-dto.ts` ran on 600 seeded inputs (days that are mis-shaped, do not exist or
//! carry stray spaces, and the page parameters).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::accounting::input::{journal_query, period_query};
use serde_json::{Value, json};

#[test]
fn queries_are_accepted_and_refused_like_the_legacy_pipe() {
    parity_kit::run("accounting_dto", 0.0, |i| {
        let body = i.get("body").unwrap_or(&Value::Null);
        let kept = match i["dto"].as_str().unwrap() {
            "period" => period_query(body),
            _ => journal_query(body),
        };
        match kept {
            Ok(value) => json!({"ok": value.into_value()}),
            Err(error) => json!({"err": Value::String(error.problem("t").detail)}),
        }
    })
    .unwrap();
}
