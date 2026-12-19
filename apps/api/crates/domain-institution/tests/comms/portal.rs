//! A/B parity: the month a parent asks about and whether a guardian may be invited, against
//! `legacy/src/portal` run on seeded inputs (`parity/gen/portal.ts`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_institution::portal::{
    InviteContext, invite_block, month_bounds, parse_month, portal_status,
};
use serde_json::{Value, json};

#[test]
fn a_month_is_read_and_bounded_like_the_legacy() {
    parity_kit::run("portal_month", 0.0, |i| {
        let month = i["raw"].as_str().and_then(parse_month);
        let bounds = month.and_then(month_bounds);
        json!({
            "month": month,
            "bounds": bounds.map_or(Value::Null, |(from, to)| json!({"from": from, "to": to})),
        })
    })
    .unwrap();
}

#[test]
fn where_a_guardian_stands_with_the_portal_is_judged_like_the_legacy() {
    parity_kit::run("portal_status", 0.0, |i| {
        let status = portal_status(
            i["hasAccess"].as_bool().unwrap(),
            i["expiresMs"].as_i64(),
            i["nowMs"].as_i64().unwrap(),
        );
        json!({"status": status})
    })
    .unwrap();
}

#[test]
fn an_invitation_is_blocked_for_the_same_reasons_as_the_legacy() {
    parity_kit::run("portal_invite_block", 0.0, |i| {
        let is_portal = |name: &str| i[name].as_str().map(|role| role == "guardian");
        let reason = invite_block(&InviteContext {
            has_email: !i["email"].as_str().unwrap().is_empty(),
            membership_is_portal: is_portal("membership"),
            invitation_is_portal: is_portal("invitation"),
        });
        json!({"reason": reason})
    })
    .unwrap();
}
