//! A/B parity: the rollover plan against the legacy validation pipe, which `parity/gen/rollover-dto.ts`
//! ran on 1,500 seeded plans (moves and students set aside that are mis-shaped at every level, lists
//! inside lists, oversized lists, bodies that are not objects).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::rollover::input::rollover_body;
use serde_json::{Value, json};

#[test]
fn plans_are_accepted_and_refused_like_the_legacy_pipe() {
    parity_kit::run("rollover_dto", 0.0, |i| {
        let body = i.get("body").unwrap_or(&Value::Null);
        match rollover_body(body) {
            Ok(value) => json!({"ok": value.into_value()}),
            Err(error) => json!({"err": Value::String(error.problem("t").detail)}),
        }
    })
    .unwrap();
}
