//! A/B parity: the ledger's request bodies and query strings against the legacy validation pipe,
//! which `parity/gen/ledger-dto.ts` ran on 900 seeded inputs. The ledger is new, so the fixture's
//! classes are written in that file with the legacy decorators; what is proved here is that the Rust
//! pipe judges those declarations the way the legacy pipe does (the field judged first, the sentence
//! of each failure, the value kept after `@Trim` and `@Type(() => Number)`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::ledger::input::judged;
use serde_json::{Value, json};

#[test]
fn bodies_and_queries_are_accepted_and_refused_like_the_legacy_pipe() {
    parity_kit::run("ledger_dto", 0.0, |i| {
        let body = i.get("body").unwrap_or(&Value::Null);
        match judged(i["dto"].as_str().unwrap(), body) {
            Ok(kept) => json!({"ok": kept}),
            Err(error) => json!({"err": Value::String(error.problem("t").detail)}),
        }
    })
    .unwrap();
}
