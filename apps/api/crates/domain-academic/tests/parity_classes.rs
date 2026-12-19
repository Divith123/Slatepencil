//! A/B parity: the class rules against `legacy/src/classes/*.ts`, with the legacy functions run on
//! 200 seeded inputs each (including JavaScript's odd readings of text as numbers).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use domain_academic::classes::{
    MatchableClass, Matched, match_class, name_for_new_class, parse_stage, read_capacity,
};
use serde_json::{Value, json};

struct Named {
    id: String,
    name: String,
}

impl MatchableClass for Named {
    fn name(&self) -> &str {
        &self.name
    }
}

fn classes(i: &Value) -> Vec<Named> {
    i["classes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| Named {
            id: c["id"].as_str().unwrap().to_owned(),
            name: c["name"].as_str().unwrap().to_owned(),
        })
        .collect()
}

#[test]
fn capacity_is_read_the_same() {
    parity_kit::run("classes_read_capacity", 0.0, |i| {
        match read_capacity(&i["value"]) {
            Ok(v) => json!({"ok": v}),
            Err(()) => json!({"error": true}),
        }
    })
    .unwrap();
}

#[test]
fn stages_are_read_the_same() {
    parity_kit::run("classes_parse_stage", 0.0, |i| {
        match parse_stage(&i["value"]) {
            None => json!({"invalid": true}),
            Some(stage) => json!({"stage": stage.map(domain_academic::classes::Stage::as_str)}),
        }
    })
    .unwrap();
}

#[test]
fn a_typed_name_finds_the_same_class() {
    parity_kit::run("classes_match", 0.0, |i| {
        let list = classes(i);
        match match_class(i["input"].as_str().unwrap(), &list) {
            Matched::One(c) => json!({"id": c.id}),
            Matched::None { ambiguous } => json!({"none": true, "ambiguous": ambiguous}),
        }
    })
    .unwrap();
}

#[test]
fn a_new_class_is_named_the_same() {
    parity_kit::run("classes_new_name", 0.0, |i| {
        json!(name_for_new_class(
            i["input"].as_str().unwrap(),
            &classes(i)
        ))
    })
    .unwrap();
}
