//! A/B parity: what an institution calls things, and saying a template in those words, against
//! `packages/shared/src/institution` run on seeded profiles and templates
//! (`parity/gen/vocabulary.ts`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_institution::vocabulary::{Terms, phrase, terms_of_workspace};
use serde_json::{Value, json};

fn terms(profile: &Value) -> Terms {
    terms_of_workspace(
        profile["type"].as_str().unwrap_or_default(),
        profile["institutionKind"].as_str().unwrap_or_default(),
        profile["countryCode"].as_str().unwrap_or_default(),
        &profile["registration"],
    )
}

#[test]
fn a_template_is_said_like_the_legacy() {
    parity_kit::run("vocabulary_phrase", 0.0, |i| {
        match phrase(i["template"].as_str().unwrap(), &terms(&i["profile"])) {
            Ok(text) => json!({"ok": text}),
            Err(_) => json!({"err": true}),
        }
    })
    .unwrap();
}

#[test]
fn every_concept_is_called_by_the_same_word() {
    const CONCEPTS: [&str; 21] = [
        "person",
        "group",
        "section",
        "guardian",
        "staff",
        "subject",
        "lead",
        "notice",
        "period",
        "parent",
        "institution",
        "head",
        "exam",
        "academicYear",
        "term",
        "reportCard",
        "idNumber",
        "joined",
        "joinDate",
        "admissions",
        "leads",
    ];
    parity_kit::run("vocabulary_terms", 0.0, |i| {
        let terms = terms(&i["profile"]);
        let mut words = serde_json::Map::new();
        for (at, concept) in CONCEPTS.iter().enumerate() {
            let mut capital = (*concept).to_owned();
            capital[..1].make_ascii_uppercase();
            let value = if at < 16 {
                let said_one = phrase(&format!("{{{capital}}}"), &terms).unwrap();
                let said_many = phrase(&format!("{{{capital}.many}}"), &terms).unwrap();
                json!({"one": said_one, "many": said_many})
            } else {
                json!(phrase(&format!("{{{capital}}}"), &terms).unwrap())
            };
            words.insert((*concept).to_owned(), value);
        }
        json!({"words": words})
    })
    .unwrap();
}
