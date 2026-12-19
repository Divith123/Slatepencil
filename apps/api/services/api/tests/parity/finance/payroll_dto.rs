//! A/B parity: the payroll bodies and query strings against the legacy validation pipe, which
//! `parity/gen/payroll-dto.ts` ran on 1200 seeded inputs (wrong types, long and emoji text, odd
//! numbers, nested lists with bad entries, bodies that are not objects).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::payroll::request::input::{
    balances_body, claim_body, claim_decision_body, date_query, leave_decision_body,
    leave_request_body, leave_type_body, line_body, list_query, my_leave_body, run_body,
    shifts_body, structure_body, time_body,
};
use serde_json::{Value, json};

#[test]
fn bodies_and_queries_are_accepted_and_refused_like_the_legacy_pipe() {
    parity_kit::run("payroll_dto", 0.0, |i| {
        let body = i.get("body").unwrap_or(&Value::Null);
        let checked = match i["dto"].as_str().unwrap() {
            "structure" => structure_body(body),
            "leaveType" => leave_type_body(body),
            "leaveRequest" => leave_request_body(body),
            "leaveDecision" => leave_decision_body(body),
            "balances" => balances_body(body),
            "time" => time_body(body),
            "shifts" => shifts_body(body),
            "run" => run_body(body),
            "line" => line_body(body),
            "claim" => claim_body(body),
            "claimDecision" => claim_decision_body(body),
            "myLeave" => my_leave_body(body),
            "list" => list_query(body),
            _ => date_query(body),
        };
        match checked {
            Ok(kept) => json!({"ok": kept.into_value()}),
            Err(error) => json!({"err": Value::String(error.problem("t").detail)}),
        }
    })
    .unwrap();
}
