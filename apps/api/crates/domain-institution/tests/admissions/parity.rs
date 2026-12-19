//! A/B parity: the admissions rules against `legacy/src/admissions/*.ts`, with the legacy
//! functions run on seeded inputs (`parity/gen/admissions.ts`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_institution::admissions::{
    ApplicantFacts, OrderKey, can_move, clean_paper_name, default_checklist, effects_of, has_seat,
    is_open, is_stage, next_stages, read_sort, seats_left, sources_in, why_not,
};
use serde_json::{Value, json};

fn text(i: &Value, name: &str) -> String {
    i[name].as_str().unwrap().to_owned()
}

#[test]
fn a_move_is_refused_in_the_same_words() {
    parity_kit::run("admissions_why_not", 0.0, |i| {
        let f = &i["facts"];
        let facts = ApplicantFacts {
            phone: text(f, "phone"),
            email: text(f, "email"),
            has_class: !f["classId"].is_null(),
            has_offer_section: !f["offerSectionId"].is_null(),
            total_documents: f["totalDocuments"].as_i64().unwrap(),
            unverified_documents: f["unverifiedDocuments"].as_i64().unwrap(),
        };
        json!({"refused": why_not(&text(i, "from"), &text(i, "to"), &facts, &text(i, "reason"))})
    })
    .unwrap();
}

#[test]
fn a_move_has_the_same_effects_and_the_same_roads() {
    parity_kit::run("admissions_effects", 0.0, |i| {
        let (from, to) = (text(i, "from"), text(i, "to"));
        let e = effects_of(&from, &to, &text(i, "today"));
        let mut effects = serde_json::Map::new();
        if let Some(day) = e.applied_on {
            effects.insert("appliedOn".into(), json!(day));
        }
        if let Some(day) = e.offered_on {
            effects.insert("offeredOn".into(), json!(day));
        }
        if e.clear_offer_section {
            effects.insert("offerSectionId".into(), Value::Null);
        }
        if e.clear_closed_reason {
            effects.insert("closedReason".into(), json!(""));
        }
        json!({"effects": effects, "next": next_stages(&from), "can": can_move(&from, &to), "open": is_open(&from)})
    })
    .unwrap();
}

#[test]
fn seats_are_counted_the_same() {
    parity_kit::run("admissions_seats", 0.0, |i| {
        let capacity = i["capacity"].as_i64();
        let (students, offers) = (i["students"].as_i64().unwrap(), i["offers"].as_i64().unwrap());
        json!({"left": seats_left(capacity, students, offers), "has": has_seat(capacity, students, offers)})
    })
    .unwrap();
}

#[test]
fn the_checklist_and_a_paper_name_are_the_same() {
    parity_kit::run("admissions_checklist", 0.0, |i| {
        json!({
            "checklist": default_checklist(&text(i, "kind")),
            "paper": clean_paper_name(&text(i, "paper")),
            "stage": is_stage(&text(i, "word")),
        })
    })
    .unwrap();
}

#[test]
fn the_words_of_a_filter_and_a_sort_are_read_the_same() {
    parity_kit::run("admissions_query", 0.0, |i| {
        let order = read_sort(Some(&text(i, "sort")));
        let key = match order.key {
            OrderKey::Name => "name",
            OrderKey::Stage => "stage",
            OrderKey::Class => "class",
            OrderKey::Source => "source",
            OrderKey::Enquired => "enquired",
            OrderKey::Applied => "applied",
            OrderKey::Phone => "phone",
            OrderKey::Recent => "recent",
        };
        json!({
            "sources": sources_in(Some(&text(i, "sources"))),
            "sort": {"key": key, "descending": order.descending},
        })
    })
    .unwrap();
}
