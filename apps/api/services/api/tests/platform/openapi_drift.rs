//! The checked-in `openapi.json` is what the handlers generate. A route, a field or a status code
//! cannot change without this file changing in the same commit, and the web and mobile clients are
//! generated from this file, so they cannot drift from the server either.
//!
//! Regenerate with `cargo run -p api --bin openapi > services/api/openapi.json`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[test]
fn openapi_json_matches_the_handlers() {
    let (_, document) = api::app::build();
    let generated = document.to_pretty_json().unwrap();
    let checked_in = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/openapi.json"))
        .expect("services/api/openapi.json exists; run `cargo run -p api --bin openapi > services/api/openapi.json`");
    assert_eq!(
        checked_in.trim_end(),
        generated.trim_end(),
        "services/api/openapi.json is stale; regenerate it with `cargo run -p api --bin openapi > services/api/openapi.json`"
    );
}

#[test]
fn every_operation_has_an_id_a_tag_and_a_declared_error_shape() {
    let (_, document) = api::app::build();
    let json = serde_json::to_value(&document).unwrap();
    for (path, item) in json["paths"].as_object().unwrap() {
        for (method, op) in item.as_object().unwrap() {
            assert!(
                op["operationId"].is_string(),
                "{method} {path} has no operationId"
            );
            assert!(
                op["tags"].as_array().is_some_and(|t| !t.is_empty()),
                "{method} {path} has no tag"
            );
            if !matches!(
                path.as_str(),
                "/" | "/health" | "/ready" | "/v1/reference/rates"
            ) {
                assert!(
                    op["responses"]["401"].is_object(),
                    "{method} {path} does not declare 401"
                );
                assert!(
                    op["responses"]["401"]["content"]["application/problem+json"].is_object(),
                    "{method} {path}: 401 is not a problem+json"
                );
            }
        }
    }
}

#[test]
fn no_two_operations_share_an_operation_id() {
    let (_, document) = api::app::build();
    let json = serde_json::to_value(&document).unwrap();
    let mut seen = std::collections::HashMap::new();
    for (path, item) in json["paths"].as_object().unwrap() {
        for (method, op) in item.as_object().unwrap() {
            let id = op["operationId"].as_str().unwrap().to_owned();
            if let Some(first) = seen.insert(id.clone(), format!("{method} {path}")) {
                panic!("operationId {id} names both {first} and {method} {path}");
            }
        }
    }
}
