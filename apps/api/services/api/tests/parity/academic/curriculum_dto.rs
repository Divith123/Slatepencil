//! A/B parity: the curriculum's bodies and query strings against the legacy validation pipe, which
//! `parity/gen/curriculum-dto.ts` ran on 900 seeded inputs (wrong types, long and emoji text, odd
//! numbers, dates that only look real, bodies that are not objects).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::curriculum::input::judged;
use serde_json::{Value, json};

#[test]
fn bodies_and_queries_are_accepted_and_refused_like_the_legacy_pipe() {
    parity_kit::run("curriculum_dto", 0.0, |i| {
        let body = i.get("body").unwrap_or(&Value::Null);
        match judged(i["dto"].as_str().unwrap(), body) {
            Ok(kept) => json!({"ok": kept}),
            Err(error) => json!({"err": Value::String(error.problem("t").detail)}),
        }
    })
    .unwrap();
}
