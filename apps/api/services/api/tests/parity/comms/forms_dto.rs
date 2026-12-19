//! A/B parity: the forms bodies and query strings against the legacy validation pipe, which
//! `parity/gen/forms-dto.ts` ran on 1500 seeded inputs (the decorators `Declared` does not carry:
//! booleans, arrays of ids, objects, a date that is optional but not nullable).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::forms::{
    request::input::{answer_kept, form_kept},
    request::query::{forms_query, page_query, recipients_query},
};
use serde_json::{Value, json};

#[test]
fn bodies_and_queries_are_accepted_and_refused_like_the_legacy_pipe() {
    parity_kit::run("forms_dto", 0.0, |i| {
        let body = i.get("body").unwrap_or(&Value::Null);
        let kept = match i["dto"].as_str().unwrap() {
            "form" => form_kept(body),
            "answer" => answer_kept(body),
            "forms" => forms_query(body).map(api::http::Checked::into_value),
            "recipients" => recipients_query(body).map(api::http::Checked::into_value),
            _ => page_query(body).map(api::http::Checked::into_value),
        };
        match kept {
            Ok(kept) => json!({"ok": kept}),
            Err(error) => json!({"err": Value::String(error.problem("t").detail)}),
        }
    })
    .unwrap();
}
