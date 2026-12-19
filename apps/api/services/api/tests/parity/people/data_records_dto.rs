//! A/B parity: the list a download names in the address against the legacy validation pipe, which
//! `parity/gen/data-records-dto.ts` ran on seeded names (the eight lists, wrong case, padding,
//! path-like text and names off the object prototype).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::data_records::dataset_param;
use serde_json::{Value, json};

#[test]
fn a_list_is_named_or_refused_like_the_legacy_pipe() {
    parity_kit::run("data_records_dto", 0.0, |i| {
        let name = i["dataset"].as_str().unwrap();
        match dataset_param(name) {
            Ok(dataset) => json!({"ok": {"dataset": dataset.id()}}),
            Err(error) => json!({"err": Value::String(error.problem("t").detail)}),
        }
    })
    .unwrap();
}
