//! A/B parity: the fee structure's and the charges' bodies and query strings against the legacy
//! validation pipe, which `parity/gen/fees-dto.ts` ran on 1,200 seeded inputs (wrong types, long and
//! emoji text, odd numbers, odd days, id lists of every size, bodies that are not objects).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::fees::request::dto::{
    charge_changes, charge_run_body, charges_body, dues_query, fee_item_body, fee_item_changes,
};
use serde_json::{Value, json};

#[test]
fn bodies_and_queries_are_accepted_and_refused_like_the_legacy_pipe() {
    parity_kit::run("fees_dto", 0.0, |i| {
        let body = i.get("body").unwrap_or(&Value::Null);
        let kept = match i["dto"].as_str().unwrap() {
            "item" => fee_item_body(body).map(api::fees::Kept::into_value),
            "itemChanges" => fee_item_changes(body).map(api::fees::Kept::into_value),
            "run" => charge_run_body(body).map(api::fees::Kept::into_value),
            "charges" => charges_body(body).map(api::fees::Kept::into_value),
            "chargeChanges" => charge_changes(body).map(api::fees::Kept::into_value),
            _ => dues_query(body),
        };
        match kept {
            Ok(value) => json!({"ok": value}),
            Err(error) => json!({"err": Value::String(error.problem("t").detail)}),
        }
    })
    .unwrap();
}
