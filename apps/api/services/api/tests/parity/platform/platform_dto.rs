//! A/B parity: the request bodies and query strings of the integrations, workflows and bulk
//! modules against the legacy validation pipe, which `parity/gen/platform-dto.ts` ran on 2,400
//! seeded inputs (wrong types, over-long and emoji text, odd numbers, bodies that are not objects).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::{
    bulk::input as bulk, integrations::input as integrations, workflows::input as workflows,
};
use serde_json::{Value, json};

#[test]
fn bodies_and_queries_are_accepted_and_refused_like_the_legacy_pipe() {
    parity_kit::run("platform_dto", 0.0, |i| {
        let body = i.get("body").unwrap_or(&Value::Null);
        let checked = match i["dto"].as_str().unwrap() {
            "client" => integrations::client_body(body),
            "rotate" => integrations::rotate_body(body),
            "webhook" => integrations::webhook_body(body),
            "deliveries" => integrations::deliveries_query(body),
            "roster" => integrations::roster_query(body),
            "flow" => workflows::flow_body(body),
            "simulate" => workflows::simulate_body(body),
            "start" => workflows::start_body(body),
            "decision" => workflows::decision_body(body),
            "note" => workflows::note_body(body),
            "reassign" => workflows::reassign_body(body),
            "cases" => workflows::cases_query(body),
            "queue" => workflows::queue_query(body),
            "import" => {
                bulk::kept_fields(body, false).map(|v| v.as_object().cloned().unwrap_or_default())
            }
            _ => bulk::kept_fields(body, true).map(|v| v.as_object().cloned().unwrap_or_default()),
        };
        match checked {
            Ok(kept) => json!({"ok": Value::Object(kept)}),
            Err(error) => json!({"err": error.problem("t").detail}),
        }
    })
    .unwrap();
}
