//! A/B parity: the bodies and query strings of the workspace, onboarding and assistant routes
//! against the legacy validation pipe, which `parity/gen/workspace-dto.ts` ran on 1,200 seeded
//! inputs (wrong types, long and emoji text, address lists of every shape, sections that are not
//! objects, bodies that are not objects).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::{ai::input as ai, onboarding::input as onboarding, workspace::input as workspace};
use serde_json::{Value, json};

#[test]
fn bodies_and_queries_are_accepted_and_refused_like_the_legacy_pipe() {
    parity_kit::run("workspace_dto", 0.0, |i| {
        let body = i.get("body").unwrap_or(&Value::Null);
        let judged = match i["dto"].as_str().unwrap() {
            dto @ ("role" | "invite" | "accept") => workspace::judged(dto, body),
            dto @ ("workspace" | "availability" | "discard" | "setup") => {
                onboarding::judged(dto, body)
            }
            dto => ai::judged(dto, body),
        };
        match judged {
            Ok(kept) => json!({"ok": kept}),
            Err(error) => json!({"err": Value::String(error.problem("t").detail)}),
        }
    })
    .unwrap();
}
