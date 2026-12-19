//! A/B parity: the homework rules against `packages/shared/src/homework/homework.ts` and
//! `legacy/src/homework/homework-marks.ts`, run on 200 seeded inputs.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_academic::homework::{
    HandedOn, MarkInput, MarkState, Progress, Submission, apply_mark, bumps_turn, completion_of,
    homework_mark_problems, is_late_hand_in, is_missing_work,
};
use serde_json::{Value, json};

fn text(v: &Value) -> Option<String> {
    v.as_str().map(str::to_owned)
}

fn mark(v: &Value) -> MarkInput {
    MarkInput {
        state: text(&v["state"]).unwrap(),
        handed_on: match v.get("handedOn") {
            None => HandedOn::Unsaid,
            Some(Value::Null) => HandedOn::Cleared,
            Some(day) => HandedOn::On(text(day).unwrap()),
        },
        note: text(&v["note"]),
        feedback: text(&v["feedback"]),
    }
}

fn submission(v: &Value) -> Submission {
    Submission {
        state: text(&v["state"]).unwrap(),
        turn: i32::try_from(v["turn"].as_i64().unwrap()).unwrap(),
        handed_on: text(&v["handedOn"]),
        note: text(&v["note"]).unwrap(),
        feedback: text(&v["feedback"]).unwrap(),
        returned_at: text(&v["returnedAt"]),
        returned_by_id: text(&v["returnedById"]),
        returned_by_name: text(&v["returnedByName"]).unwrap(),
    }
}

#[test]
fn work_is_judged_and_marked_the_same() {
    parity_kit::run("homework_rules", 0.0, |i| match i["op"].as_str().unwrap() {
        "turn" => json!({"ok": bumps_turn(i["from"].as_str().unwrap(), i["to"].as_str().unwrap())}),
        "derived" => {
            let p = &i["progress"];
            let progress = Progress {
                students: p["students"].as_i64().unwrap(),
                submitted: p["submitted"].as_i64().unwrap(),
                returned: p["returned"].as_i64().unwrap(),
                late: 0,
                missing: 0,
                excused: p["excused"].as_i64().unwrap(),
            };
            let due = i["due"].as_str().unwrap();
            json!({"ok": [
                is_late_hand_in(i["handedOn"].as_str(), due),
                is_missing_work(i["state"].as_str().unwrap(), due, i["today"].as_str().unwrap()),
                completion_of(&progress),
            ]})
        }
        "problems" => {
            let current = &i["current"];
            let state = MarkState {
                handed_on: text(&current["handedOn"]),
                note: text(&current["note"]).unwrap(),
                feedback: text(&current["feedback"]).unwrap(),
            };
            json!({"ok": homework_mark_problems(
                i["from"].as_str().unwrap(), &mark(&i["mark"]), &state, i["today"].as_str().unwrap(),
            )})
        }
        _ => {
            let patch = apply_mark(
                i["from"].as_str().unwrap(),
                &submission(&i["current"]),
                &mark(&i["mark"]),
                ("m-new", "Ms New", "2026-02-03T04:05:06.000Z"),
            );
            json!({"ok": {
                "state": patch.state, "turn": patch.turn, "handedOn": patch.handed_on, "note": patch.note,
                "feedback": patch.feedback, "returnedAt": patch.returned_at, "returnedById": patch.returned_by_id,
                "returnedByName": patch.returned_by_name,
            }})
        }
    })
    .unwrap();
}
