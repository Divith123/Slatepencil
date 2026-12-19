//! A/B parity: the admissions and leads bodies and query strings against the legacy validation
//! pipe, which `parity/gen/admissions-dto.ts` ran on 1200 seeded inputs (wrong types, long and
//! emoji text, blank owners and groups, bodies that are not objects, the page and search parameters).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::admissions::input::{
    applicant_body, applicant_changes, applicants_query, board_query, contact_body, enroll_body,
    leads_query, matches_query, move_body, paper_body, paper_status_body,
};
use serde_json::{Value, json};

#[test]
fn bodies_and_queries_are_accepted_and_refused_like_the_legacy_pipe() {
    parity_kit::run("admissions_dto", 0.0, |i| {
        let body = i.get("body").unwrap_or(&Value::Null);
        let checked = match i["dto"].as_str().unwrap() {
            "applicant" => applicant_body(body),
            "changes" => applicant_changes(body),
            "move" => move_body(body),
            "enroll" => enroll_body(body),
            "paper" => paper_body(body),
            "paperStatus" => paper_status_body(body),
            "contact" => contact_body(body),
            "applicants" => applicants_query(body),
            "board" => board_query(body),
            "leads" => leads_query(body),
            _ => matches_query(body),
        };
        match checked {
            Ok(kept) => json!({"ok": kept.into_value()}),
            Err(error) => json!({"err": Value::String(error.problem("t").detail)}),
        }
    })
    .unwrap();
}
