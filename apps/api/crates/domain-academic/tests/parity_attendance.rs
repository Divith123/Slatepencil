//! A/B parity: the attendance rules against `legacy/src/attendance/*.ts`, run on 200 seeded inputs
//! each.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::collections::HashMap;

use domain_academic::attendance::{
    Counts, Mark, Prior, attendance_percent, describe_change, diff_marks, is_working_day,
    parse_marks, parse_status, save_options, split_marks, status_label,
};
use serde_json::{Value, json};

fn text(v: &Value) -> Option<&str> {
    v.as_str()
}

fn mark(entry: &Value) -> (String, Mark) {
    (
        entry["studentId"].as_str().unwrap().to_owned(),
        Mark {
            status: text(&entry["status"]).and_then(parse_status),
            note: entry["note"].as_str().unwrap().to_owned(),
        },
    )
}

fn change_json(c: &domain_academic::attendance::MarkChange) -> Value {
    json!({
        "studentId": c.student_id, "priorStatus": c.prior_status, "priorNote": c.prior_note,
        "newStatus": c.new_status, "newNote": c.new_note,
    })
}

#[test]
fn marks_are_read_compared_and_described_the_same() {
    parity_kit::run("attendance_marks", 0.0, |i| match i["op"].as_str().unwrap() {
        "parse" => match parse_marks(i.get("raw"), usize::try_from(i["max"].as_u64().unwrap()).unwrap()) {
            Ok(entries) => json!({"ok": entries.iter().map(|(id, m)| json!([id, m.status, m.note])).collect::<Vec<_>>()}),
            Err(message) => json!({"err": message}),
        },
        "options" => {
            let body = &i["body"];
            let options = save_options(
                body["revision"].as_i64(),
                text(&body["batchId"]),
                text(&body["reason"]),
            );
            json!({"ok": {"revision": options.revision, "batchId": options.batch_id, "reason": options.reason}})
        }
        "describe" => json!({"ok": describe_change(
            text(&i["date"]).unwrap(),
            text(&i["from"]),
            text(&i["to"]),
            text(&i["lesson"]),
        )}),
        _ => {
            let mut entries: Vec<(String, Mark)> = Vec::new();
            for entry in i["entries"].as_array().unwrap() {
                let (id, m) = mark(entry);
                // The legacy's `Map` keeps a student where first named, with the last mark.
                match entries.iter_mut().find(|(seen, _)| *seen == id) {
                    Some(slot) => slot.1 = m,
                    None => entries.push((id, m)),
                }
            }
            let was: HashMap<String, Prior> = i["was"]
                .as_array()
                .unwrap()
                .iter()
                .map(|w| {
                    (
                        w["studentId"].as_str().unwrap().to_owned(),
                        Prior {
                            status: text(&w["status"]).map(str::to_owned),
                            note: w["note"].as_str().unwrap().to_owned(),
                        },
                    )
                })
                .collect();
            let (changes, standing) = diff_marks(&entries, &was);
            let split = split_marks(&entries);
            json!({"ok": {
                "diff": {"changes": changes.iter().map(change_json).collect::<Vec<_>>(), "touchesStanding": standing},
                "split": {
                    "marks": split.marks.iter().map(|(id, status, note)| json!({"studentId": id, "status": status, "note": note})).collect::<Vec<_>>(),
                    "cleared": split.cleared,
                },
            }})
        }
    })
    .unwrap();
}

#[test]
fn percentages_marks_and_school_days_are_the_same() {
    parity_kit::run("attendance_rules", 0.0, |i| match i["op"].as_str().unwrap() {
        "percent" => {
            let c = &i["counts"];
            json!({"ok": attendance_percent(&Counts {
                present: c["present"].as_i64().unwrap(),
                late: c["late"].as_i64().unwrap(),
                absent: c["absent"].as_i64().unwrap(),
                leave: c["leave"].as_i64().unwrap(),
            })})
        }
        "status" => {
            let parsed = text(&i["value"]).and_then(parse_status);
            json!({"ok": [parsed, parsed.map(status_label)]})
        }
        _ => {
            let week: Vec<&str> = i["week"].as_array().unwrap().iter().map(|d| d.as_str().unwrap()).collect();
            json!({"ok": is_working_day(text(&i["date"]).unwrap(), &week, text(&i["rule"]).unwrap())})
        }
    })
    .unwrap();
}
