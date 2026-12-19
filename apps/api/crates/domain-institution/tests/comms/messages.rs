//! A/B parity: what may be sent, how a list previews a message and how far a delivery got, against
//! `packages/shared/src/messages` run on seeded inputs (`parity/gen/messages.ts`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_institution::messages::{DeliveryTimes, message_problems, preview_of, stage_of};
use serde_json::json;

#[test]
fn what_is_wrong_with_a_message_is_said_like_the_legacy() {
    parity_kit::run("messages_problems", 0.0, |i| {
        let problems = message_problems(i["subject"].as_str(), i["body"].as_str().unwrap());
        json!({"problems": problems})
    })
    .unwrap();
}

#[test]
fn a_preview_is_cut_like_the_legacy() {
    parity_kit::run(
        "messages_preview",
        0.0,
        |i| json!({"preview": preview_of(i["body"].as_str().unwrap())}),
    )
    .unwrap();
}

#[test]
fn how_far_a_delivery_got_is_judged_like_the_legacy() {
    parity_kit::run("messages_stage", 0.0, |i| {
        let known = |name: &str| !i[name].is_null();
        let stage = stage_of(DeliveryTimes {
            acknowledged: known("acknowledgedAt"),
            read: known("readAt"),
            delivered: known("deliveredAt"),
            accepted: known("acceptedAt"),
            failed: known("failedAt"),
        });
        json!({"stage": stage})
    })
    .unwrap();
}
