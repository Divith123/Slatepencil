//! A/B parity: the library's bodies and query strings against the legacy validation pipe, which
//! `parity/gen/library-dto.ts` ran on 900 seeded inputs (wrong types, long and emoji text, odd
//! numbers, bodies that are not objects, the page and search parameters every list shares).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::library::input::{
    book_body, books_query, borrowers_query, id_body, issue_body, loans_query, rules_body,
};
use serde_json::{Value, json};

#[test]
fn bodies_and_queries_are_accepted_and_refused_like_the_legacy_pipe() {
    parity_kit::run("library_dto", 0.0, |i| {
        let body = i.get("body").unwrap_or(&Value::Null);
        let checked = match i["dto"].as_str().unwrap() {
            "book" => book_body(body),
            "issue" => issue_body(body),
            "rules" => rules_body(body),
            "id" => id_body(body),
            "books" => books_query(body),
            "loans" => loans_query(body),
            _ => borrowers_query(body),
        };
        match checked {
            Ok(kept) => json!({"ok": kept.into_value()}),
            Err(error) => json!({"err": Value::String(error.problem("t").detail)}),
        }
    })
    .unwrap();
}
