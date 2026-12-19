//! A/B parity: the requests bodies and query strings against the legacy validation pipe, which
//! `parity/gen/requests-dto.ts` ran on 1500 seeded inputs.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::requests::input::{
    assign_kept, comment_kept, decision_kept, escalate_kept, reply_kept, request_kept,
    requests_query,
};
use serde_json::{Value, json};

#[test]
fn bodies_and_queries_are_accepted_and_refused_like_the_legacy_pipe() {
    parity_kit::run("requests_dto", 0.0, |i| {
        let body = i.get("body").unwrap_or(&Value::Null);
        let kept = match i["dto"].as_str().unwrap() {
            "request" => request_kept(body),
            "assign" => assign_kept(body),
            "decision" => decision_kept(body),
            "comment" => comment_kept(body),
            "escalate" => escalate_kept(body),
            "reply" => reply_kept(body),
            _ => requests_query(body).map(api::http::Checked::into_value),
        };
        match kept {
            Ok(kept) => json!({"ok": kept}),
            Err(error) => json!({"err": Value::String(error.problem("t").detail)}),
        }
    })
    .unwrap();
}
