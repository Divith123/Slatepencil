//! A/B parity: the profile picture body against the legacy validation pipe, which
//! `parity/gen/profile-dto.ts` ran on 300 seeded inputs (the right data URLs, text and numbers of
//! the wrong kind, a text over the limit, bodies that are not objects).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::profile::input::judged;
use serde_json::{Value, json};

/// The fixture writes a long text as `{"$repeat": "x", "times": n}`; this builds it again.
fn expand(value: &Value) -> Value {
    match (value.get("$repeat"), value.get("times")) {
        (Some(Value::String(piece)), Some(Value::Number(times))) => {
            Value::String(piece.repeat(usize::try_from(times.as_u64().unwrap()).unwrap()))
        }
        _ => value.clone(),
    }
}

#[test]
fn the_picture_body_is_accepted_and_refused_like_the_legacy_pipe() {
    parity_kit::run("profile_dto", 0.0, |i| {
        let body = match i.get("body") {
            Some(Value::Object(fields)) => Value::Object(
                fields
                    .iter()
                    .map(|(name, value)| (name.clone(), expand(value)))
                    .collect(),
            ),
            Some(other) => other.clone(),
            None => Value::Null,
        };
        match judged(&body) {
            Ok(kept) => json!({"ok": kept}),
            Err(error) => json!({"err": Value::String(error.problem("t").detail)}),
        }
    })
    .unwrap();
}
