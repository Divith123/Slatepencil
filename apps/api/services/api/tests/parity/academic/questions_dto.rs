//! A/B parity: the question bank's bodies and query strings against the legacy validation pipe, which
//! `parity/gen/questions-dto.ts` ran on seeded inputs (wrong types, long and emoji text, odd
//! numbers, choices and rules of every shape, bodies that are not objects, blank filters).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::questions::judged;
use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

#[test]
fn bodies_and_queries_are_accepted_and_refused_like_the_legacy_pipe() {
    parity_kit::run("questions_dto", 0.0, |i| {
        let body = i.get("body").unwrap_or(&Value::Null);
        match judged(i["dto"].as_str().unwrap(), body) {
            Ok(kept) => json!({"ok": kept}),
            Err(error) => json!({"err": Value::String(error.problem("t").detail)}),
        }
    })
    .unwrap();
}

const SENTENCES: &[&str] = &[
    "Choose easy, medium or hard.",
    "Choose {a subject}.",
    "Each rule draws at least one question.",
    "Each rule draws at most 100 questions.",
    "Give at most 6 choices.",
    "Give the blueprint a name.",
    "How many is a whole number.",
    "Keep a choice under 500 characters.",
    "Keep a tag under 40 characters.",
    "Keep the explanation under 2,000 characters.",
    "Keep the name under 120 characters.",
    "Keep the note under 500 characters.",
    "Keep the question under 2,000 characters.",
    "Marks are a whole number.",
    "Marks are from 1 to 20.",
    "Name the paper.",
    "One of those choices was not found.",
    "Say what needs to change.",
    "That paper was not found.",
    "The offset must be a whole number.",
    "The page size must be a whole number.",
    "Use at most 20 rules.",
    "Use at most 8 tags.",
];

/// The fixture must keep reaching what it is for: each DTO is seen accepted and refused, and each
/// sentence the module's own checks can say is said at least once by the legacy pipe.
#[test]
fn the_fixture_reaches_every_dto_and_every_sentence() {
    let fixture = parity_kit::Fixture::load("questions_dto").unwrap();
    let mut seen: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut said: BTreeSet<String> = BTreeSet::new();
    for case in &fixture.cases {
        let entry = seen
            .entry(case.input["dto"].as_str().unwrap().to_owned())
            .or_default();
        match case.output.get("err").and_then(Value::as_str) {
            Some(sentence) => {
                entry.1 += 1;
                said.insert(sentence.to_owned());
            }
            None => entry.0 += 1,
        }
    }
    assert_eq!(seen.len(), 10, "{seen:?}");
    for (dto, (accepted, refused)) in &seen {
        assert!(
            *accepted > 0 && *refused > 0,
            "{dto}: {accepted} accepted, {refused} refused"
        );
    }
    for sentence in SENTENCES {
        assert!(said.contains(*sentence), "never said: {sentence}");
    }
}
