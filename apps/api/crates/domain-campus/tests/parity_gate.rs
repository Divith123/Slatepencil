//! A/B parity: the gate's rules against `packages/shared/src/gate` and `legacy/src/gate/gate-pass.ts`,
//! which `parity/gen/gate.ts` ran on seeded inputs (look-alike letters, odd whitespace, names that
//! only differ in case, width or accents, windows that open and close inside a day).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_campus::canteen::long_date;
use domain_campus::gate::{
    Claimant, HoldReason, PermissionDraft, PickupGrant, ReleaseAsk, ReleaseDecision,
    authorised_now, bars_now, decide_release, format_pass, hold_message, name_key, overstayed,
    pass_hash, pass_problem, pass_tail, permission_problems, read_pass, same_person,
};
use domain_core::calendar::{Moment, TimeWindow};
use serde_json::{Value, json};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap()
}

fn moment(v: &Value) -> Moment {
    Moment::new(s(v, "day"), s(v, "time"))
}

fn grants(v: &Value) -> Vec<PickupGrant> {
    serde_json::from_value(v.clone()).unwrap()
}

fn claimant(v: &Value) -> Claimant<'_> {
    Claimant {
        name: s(v, "name"),
        guardian_id: v["guardianId"].as_str(),
    }
}

fn text(v: &Value, key: &str) -> Option<String> {
    v[key].as_str().map(str::to_owned)
}

#[test]
fn passes_are_read_shown_and_judged_alike() {
    parity_kit::run("gate_read_pass", 0.0, |i| json!(read_pass(s(i, "text")))).unwrap();
    parity_kit::run("gate_format_pass", 0.0, |i| {
        json!(format_pass(s(i, "code")))
    })
    .unwrap();
    parity_kit::run("gate_pass_problem", 0.0, |i| {
        json!(pass_problem(
            s(i, "status"),
            s(i, "expectedOn"),
            s(i, "today"),
            long_date
        ))
    })
    .unwrap();
    parity_kit::run("gate_overstayed", 0.0, |i| {
        json!(overstayed(s(i, "arrivedDay"), s(i, "today")))
    })
    .unwrap();
    parity_kit::run("gate_pass_hash", 0.0, |i| {
        json!(pass_hash(s(i, "secret"), s(i, "workspaceId"), s(i, "pass")))
    })
    .unwrap();
    parity_kit::run("gate_pass_tail", 0.0, |i| json!(pass_tail(s(i, "pass")))).unwrap();
}

#[test]
fn people_are_told_apart_alike() {
    parity_kit::run("gate_name_key", 0.0, |i| json!(name_key(s(i, "name")))).unwrap();
    parity_kit::run("gate_same_person", 0.0, |i| {
        json!(same_person(&claimant(&i["a"]), &claimant(&i["b"])))
    })
    .unwrap();
}

#[test]
fn who_may_collect_now_is_worked_out_alike() {
    parity_kit::run("gate_bars_now", 0.0, |i| {
        let all = grants(&i["grants"]);
        json!(
            bars_now(&all, &moment(&i["now"]))
                .iter()
                .map(|g| g.id.as_str())
                .collect::<Vec<_>>()
        )
    })
    .unwrap();
    parity_kit::run("gate_authorised_now", 0.0, |i| {
        let all = grants(&i["grants"]);
        json!(
            authorised_now(&all, &moment(&i["now"]))
                .iter()
                .map(|g| g.id.as_str())
                .collect::<Vec<_>>()
        )
    })
    .unwrap();
}

#[test]
fn a_child_is_handed_over_or_held_alike() {
    parity_kit::run("gate_decide_release", 0.0, |i| {
        let all = grants(&i["grants"]);
        let now = moment(&i["now"]);
        let ask = ReleaseAsk {
            grants: &all,
            grant_id: i["grantId"].as_str(),
            name: s(i, "name"),
            id_checked: i["idChecked"].as_bool().unwrap(),
            registered: i["registered"].as_bool().unwrap(),
            already_out: i["alreadyOut"].as_bool().unwrap(),
            hold_open: i["holdOpen"].as_bool().unwrap(),
            now: &now,
        };
        match decide_release(&ask) {
            ReleaseDecision::Release { grant_id, who } => {
                json!({"outcome": "release", "grantId": grant_id, "who": who})
            }
            ReleaseDecision::Hold { reason, who } => {
                json!({"outcome": "hold", "reason": reason.as_str(), "who": who})
            }
        }
    })
    .unwrap();
    parity_kit::run("gate_hold_message", 0.0, |i| {
        json!(hold_message(
            HoldReason::parse(s(i, "reason")).unwrap(),
            s(i, "who")
        ))
    })
    .unwrap();
}

#[test]
fn a_permission_is_judged_fit_to_save_alike() {
    parity_kit::run("gate_permission_problems", 0.0, |i| {
        let window = TimeWindow {
            valid_from: text(i, "validFrom"),
            valid_until: text(i, "validUntil"),
            weekdays: i["weekdays"].as_i64(),
            from_time: text(i, "fromTime"),
            until_time: text(i, "untilTime"),
        };
        json!(permission_problems(&PermissionDraft {
            effect: s(i, "effect"),
            person_name: s(i, "personName"),
            note: s(i, "note"),
            window: &window,
        }))
    })
    .unwrap();
}
