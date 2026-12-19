//! A/B parity: how a notice is tidied, whether it is on show, how many it reaches and where a
//! reader stands, against `legacy/src/notices` and `packages/shared/src/notices` run on seeded
//! inputs (`parity/gen/notices.ts`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_institution::notices::{
    ReachCounts, ReceiptFacts, clean_body, reach_of, receipt_state, status_of,
};
use serde_json::{Value, json};

#[test]
fn a_body_is_tidied_like_the_legacy() {
    parity_kit::run("notices_clean_body", 0.0, |i| {
        // The legacy returns "" for anything that is not text; the API only ever passes text on.
        let out = i["input"].as_str().map_or_default(|text| {
            clean_body(text, usize::try_from(i["max"].as_u64().unwrap()).unwrap())
        });
        json!({"out": out})
    })
    .unwrap();
}

#[test]
fn a_notice_is_a_draft_on_show_or_expired_like_the_legacy() {
    parity_kit::run("notices_status", 0.0, |i| {
        let status = status_of(
            i["published"].as_bool().unwrap(),
            i["expiresOn"].as_str(),
            i["today"].as_str().unwrap(),
        );
        json!({"status": status.as_str()})
    })
    .unwrap();
}

#[test]
fn the_reach_of_a_notice_is_counted_like_the_legacy() {
    parity_kit::run("notices_reach", 0.0, |i| {
        let counts = ReachCounts {
            members: i["members"].as_i64().unwrap(),
            guardians: i["guardians"].as_i64().unwrap(),
            guardians_by_class: i["guardiansByClass"]
                .as_object()
                .unwrap()
                .iter()
                .map(|(class, n)| (class.clone(), n.as_i64().unwrap()))
                .collect(),
        };
        let classes: Vec<&str> = i["classIds"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c.as_str().unwrap())
            .collect();
        let reach = reach_of(
            i["audience"].as_str().unwrap(),
            i["allClasses"].as_bool().unwrap(),
            &classes,
            &counts,
        );
        json!({"reach": reach})
    })
    .unwrap();
}

#[test]
fn where_a_reader_stands_is_judged_like_the_legacy() {
    parity_kit::run("notices_receipt_state", 0.0, |i| {
        let receipt = (!i["receipt"].is_null()).then(|| {
            let r = &i["receipt"];
            ReceiptFacts {
                opened: !r["readAt"].is_null(),
                confirmed: !r["acknowledgedAt"].is_null(),
                acknowledged_revision: r["acknowledgedRevision"]
                    .as_i64()
                    .map(|n| i32::try_from(n).unwrap()),
            }
        });
        let revision = i32::try_from(i["revision"].as_i64().unwrap()).unwrap();
        let state: Value =
            json!(receipt_state(receipt, revision, i["asks"].as_bool().unwrap()).as_str());
        json!({"state": state})
    })
    .unwrap();
}
