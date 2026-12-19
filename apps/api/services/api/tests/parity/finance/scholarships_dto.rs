//! A/B parity: the scholarship routes' bodies and query strings against the legacy validation pipe,
//! which `parity/gen/scholarships-dto.ts` ran on 1,500 seeded inputs (wrong types, long and emoji
//! text, odd numbers, odd days, name lists of every kind, bodies that are not objects).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::scholarships::input::{
    award_body, awards_query, decision_body, revoke_body, scheme_body, schemes_query,
};
use serde_json::{Value, json};

#[test]
fn bodies_and_queries_are_accepted_and_refused_like_the_legacy_pipe() {
    parity_kit::run("scholarships_dto", 0.0, |i| {
        let body = i.get("body").unwrap_or(&Value::Null);
        let kept = match i["dto"].as_str().unwrap() {
            "scheme" => scheme_body(body),
            "award" => award_body(body),
            "decision" => decision_body(body),
            "revoke" => revoke_body(body),
            "awards" => awards_query(body),
            _ => schemes_query(body),
        };
        match kept {
            Ok(value) => json!({"ok": value.into_value()}),
            Err(error) => json!({"err": Value::String(error.problem("t").detail)}),
        }
    })
    .unwrap();
}
