//! A/B parity: the hostel's rules against `packages/shared/src/hostel/hostel.ts`, which
//! `parity/gen/hostel.ts` ran on seeded inputs (leap days, month ends, spans past the longest
//! leave, days that only look real).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_campus::hostel::{
    NightState, away_on, can_cancel, can_decide, leave_nights, leave_problems, needs_attention,
    night_state, nights_counted,
};
use serde_json::{Value, json};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap()
}

fn state_of(word: &str) -> NightState {
    match word {
        "present" => NightState::Present,
        "absent" => NightState::Absent,
        "on_leave" => NightState::OnLeave,
        _ => NightState::Waiting,
    }
}

#[test]
fn the_nights_of_a_leave_are_counted_alike() {
    parity_kit::run("hostel_leave_nights", 0.0, |i| {
        json!(leave_nights(s(i, "leavesOn"), s(i, "returnsOn")))
    })
    .unwrap();
    parity_kit::run("hostel_away_on", 0.0, |i| {
        json!(away_on(s(i, "leavesOn"), s(i, "returnsOn"), s(i, "night")))
    })
    .unwrap();
    parity_kit::run(
        "hostel_leave_can",
        0.0,
        |i| json!({"decide": can_decide(s(i, "status")), "cancel": can_cancel(s(i, "status"))}),
    )
    .unwrap();
    parity_kit::run("hostel_leave_problems", 0.0, |i| {
        json!(leave_problems(
            s(i, "leavesOn"),
            s(i, "returnsOn"),
            s(i, "today")
        ))
    })
    .unwrap();
}

#[test]
fn a_night_is_shown_and_added_up_alike() {
    parity_kit::run("hostel_night_state", 0.0, |i| {
        json!(night_state(i["mark"].as_str(), i["onLeave"].as_bool().unwrap()).as_str())
    })
    .unwrap();
    parity_kit::run("hostel_night_counts", 0.0, |i| {
        let states = i["states"]
            .as_array()
            .unwrap()
            .iter()
            .map(|w| state_of(w.as_str().unwrap()));
        serde_json::to_value(nights_counted(states)).unwrap()
    })
    .unwrap();
    parity_kit::run("hostel_needs_attention", 0.0, |i| {
        json!(needs_attention(state_of(s(i, "state"))))
    })
    .unwrap();
}
