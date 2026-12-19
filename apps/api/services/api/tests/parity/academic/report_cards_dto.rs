//! A/B parity: the report-card routes' bodies and query strings against the legacy validation pipe,
//! which `parity/gen/report-cards-dto.ts` ran on seeded inputs (wrong types, long and emoji text,
//! the scope fields in every combination, bodies that are not objects).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::report_cards::judged;
use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

#[test]
fn bodies_and_queries_are_accepted_and_refused_like_the_legacy_pipe() {
    parity_kit::run("report_cards_dto", 0.0, |i| {
        let body = i.get("body").unwrap_or(&Value::Null);
        match judged(i["dto"].as_str().unwrap(), body) {
            Ok(kept) => json!({"ok": kept}),
            Err(error) => json!({"err": Value::String(error.problem("t").detail)}),
        }
    })
    .unwrap();
}

const SENTENCES: &[&str] = &["Keep a remark under 600 characters."];

/// The fixture must keep reaching what it is for: each DTO is seen accepted and refused, and each
/// sentence the module's own checks can say is said at least once by the legacy pipe.
#[test]
fn the_fixture_reaches_every_dto_and_every_sentence() {
    let fixture = parity_kit::Fixture::load("report_cards_dto").unwrap();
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
    assert_eq!(seen.len(), 5, "{seen:?}");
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
