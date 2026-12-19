//! A/B parity: the bodies of the academic-year endpoints against the legacy validation pipe, which
//! `parity/gen/academic-dto.ts` ran on 600 seeded bodies (wrong types, long strings, emoji, odd
//! numbers, bodies that are not objects).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::academic::input::{period_body, reopen_body, year_body};
use serde_json::{Value, json};

#[test]
fn bodies_are_accepted_and_refused_like_the_legacy_pipe() {
    parity_kit::run("academic_dto", 0.0, |i| {
        let body = &i["body"];
        let checked = match i["dto"].as_str().unwrap() {
            "year" => year_body(body),
            "period" => period_body(body),
            _ => reopen_body(body),
        };
        match checked {
            Ok(kept) => json!({"ok": kept.into_value()}),
            Err(error) => {
                let message = error.problem("t").detail;
                json!({"err": Value::String(message)})
            }
        }
    })
    .unwrap();
}
