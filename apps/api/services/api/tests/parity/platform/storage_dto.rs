//! A/B parity: the upload body and the development inbox's query string against the legacy
//! validation pipe, which `parity/gen/storage-dto.ts` and `parity/gen/email-dto.ts` ran on seeded
//! input (data URLs at and over the limit, wrong types, long and emoji text).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use serde_json::{Map, Value, json};

/// `{ "$repeat": [text, count] }` stands for a text too long to keep in a fixture.
fn expand(value: &Value) -> Value {
    match value.get("$repeat").and_then(Value::as_array) {
        Some(parts) => {
            let unit = parts[0].as_str().unwrap();
            let count = usize::try_from(parts[1].as_u64().unwrap()).unwrap();
            Value::String(unit.repeat(count))
        }
        None => value.clone(),
    }
}

/// A kept text over 100 UTF-16 units is described by its length and its first characters.
fn shrink(value: Value) -> Value {
    match value {
        Value::String(text) if text.encode_utf16().count() > 100 => json!({
            "$len": text.encode_utf16().count(),
            "$head": text.chars().take(8).collect::<String>(),
        }),
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(key, value)| (key, shrink(value)))
                .collect::<Map<_, _>>(),
        ),
        other => other,
    }
}

#[test]
fn an_upload_body_is_accepted_and_refused_like_the_legacy_pipe() {
    parity_kit::run("storage_dto", 0.0, |i| {
        let body = match &i["body"] {
            Value::Object(map) => Value::Object(
                map.iter()
                    .map(|(key, value)| (key.clone(), expand(value)))
                    .collect(),
            ),
            other => other.clone(),
        };
        match api::storage::input::judged(&body) {
            Ok(kept) => json!({"ok": shrink(kept)}),
            Err(error) => json!({"err": Value::String(error.problem("t").detail)}),
        }
    })
    .unwrap();
}

#[test]
fn a_dev_inbox_query_is_accepted_and_refused_like_the_legacy_pipe() {
    parity_kit::run("email_dto", 0.0, |i| match api::email::judged(&i["body"]) {
        Ok(kept) => json!({"ok": kept}),
        Err(error) => json!({"err": Value::String(error.problem("t").detail)}),
    })
    .unwrap();
}
