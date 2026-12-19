//! A/B parity: the rules for an institution's kind, registration, wizard answers and invitations
//! against the legacy TypeScript, run on seeded inputs (`parity/gen/workspace-rules.ts`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_institution::workspace::{
    is_subdomain, kind_or, parse_emails, read_kind, registration_problems, sanitize_registration,
    str_of, validate,
};
use serde_json::{Value, json};

#[test]
fn a_kind_is_read_like_the_legacy() {
    parity_kit::run("workspace_kind", 0.0, |i| {
        let type_ = i["type"].as_str().unwrap();
        let kind = i["kind"].as_str();
        let known = ["school", "college", "university", "training", "other"].contains(&type_);
        json!({
            "read": read_kind(type_, kind),
            "or": if i["kind"].is_string() || i["kind"].is_null() {
                kind_or(if known { type_ } else { "school" }, kind)
            } else {
                String::new()
            },
        })
    })
    .unwrap();
}

#[test]
fn a_registration_is_reduced_to_what_is_valid() {
    parity_kit::run("workspace_registration", 0.0, |i| {
        let value = i.get("value").unwrap_or(&Value::Null);
        json!({
            "kept": serde_json::to_value(sanitize_registration(value)).unwrap(),
            "problems": registration_problems(value),
        })
    })
    .unwrap();
}

#[test]
fn the_wizards_answers_are_judged_like_the_legacy() {
    parity_kit::run("workspace_payload", 0.0, |i| {
        let payload = i.as_object().cloned().unwrap_or_default();
        json!({"errors": validate(&payload)})
    })
    .unwrap();
}

#[test]
fn an_answer_is_cut_to_its_length() {
    parity_kit::run("workspace_str", 0.0, |i| {
        let max = usize::try_from(i["max"].as_i64().unwrap()).unwrap();
        json!({
            "kept": str_of(i.get("value"), max),
            "label": is_subdomain(i["label"].as_str().unwrap()),
        })
    })
    .unwrap();
}

#[test]
fn addresses_are_sorted_like_the_legacy() {
    parity_kit::run("workspace_emails", 0.0, |i| {
        let sorted = parse_emails(i.get("input").unwrap_or(&Value::Null));
        json!({"valid": sorted.valid, "invalid": sorted.invalid})
    })
    .unwrap();
}
