//! A/B parity: the ID-card rules against `packages/shared/src/cards`, which
//! `parity/gen/cards-rules.ts` ran on 200 seeded inputs each.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_campus::cards::{
    CardFacts, add_months, card_label, card_state, decide_access, denial_message, given_to,
    last_day_of_card, validity_problem,
};
use domain_core::calendar::{Moment, TimeWindow};
use serde_json::{Value, json};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap()
}

fn text(v: &Value, key: &str) -> Option<String> {
    v[key].as_str().map(str::to_owned)
}

#[test]
fn cards_are_numbered_and_dated_alike() {
    parity_kit::run("cards_label", 0.0, |i| {
        json!(card_label(i["number"].as_i64().unwrap()))
    })
    .unwrap();
    parity_kit::run("cards_add_months", 0.0, |i| {
        json!(add_months(s(i, "day"), i["months"].as_i64().unwrap()))
    })
    .unwrap();
    parity_kit::run("cards_last_day_of_card", 0.0, |i| {
        json!(last_day_of_card(
            s(i, "from"),
            i["months"].as_i64().unwrap()
        ))
    })
    .unwrap();
    parity_kit::run("cards_validity_problem", 0.0, |i| {
        json!(validity_problem(
            s(i, "from"),
            i["months"].as_i64().unwrap()
        ))
    })
    .unwrap();
    parity_kit::run("cards_card_state", 0.0, |i| {
        json!(card_state(
            s(i, "status"),
            s(i, "validFrom"),
            s(i, "validUntil"),
            s(i, "today")
        ))
    })
    .unwrap();
}

#[test]
fn a_door_opens_and_refuses_in_the_same_words() {
    parity_kit::run("cards_decide_access", 0.0, |i| {
        let card = i.get("card").filter(|c| !c.is_null()).map(|c| CardFacts {
            revoked: s(c, "status") == "revoked",
            valid_from: s(c, "validFrom").to_owned(),
            valid_until: s(c, "validUntil").to_owned(),
            holder_active: c["holderActive"].as_bool().unwrap(),
        });
        let window = i
            .get("window")
            .filter(|w| !w.is_null())
            .map(|w| TimeWindow {
                valid_from: text(w, "validFrom"),
                valid_until: text(w, "validUntil"),
                weekdays: w["weekdays"].as_i64(),
                from_time: text(w, "fromTime"),
                until_time: text(w, "untilTime"),
            });
        let now = Moment::new(s(&i["now"], "day"), s(&i["now"], "time"));
        match decide_access(
            card.as_ref(),
            i["zoneOpen"].as_bool(),
            window.as_ref(),
            &now,
        ) {
            None => json!({"granted": true}),
            Some(reason) => json!({"granted": false, "reason": reason}),
        }
    })
    .unwrap();
    parity_kit::run("cards_denial_message", 0.0, |i| {
        json!(denial_message(s(i, "reason"), i["revoked"].as_str()))
    })
    .unwrap();
    parity_kit::run("cards_given_to", 0.0, |i| {
        json!(given_to(s(i, "zone"), s(i, "holder")))
    })
    .unwrap();
}
