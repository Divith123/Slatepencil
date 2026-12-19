//! A/B parity: what a note, a task and a meeting may hold, and when a meeting counts as still to
//! come, against the legacy `records/fields.ts` and `records/meetings.service.ts`, run on seeded
//! inputs (`parity/gen/records-fields.ts`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::records::{clean_body, phase_of, read_meeting, read_note, read_task};
use serde_json::{Map, Value, json};

fn object(value: &Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap_or_default()
}

#[test]
fn a_note_is_read_like_the_legacy() {
    parity_kit::run("records_note", 0.0, |i| {
        let current = i["current"]
            .as_object()
            .map(|c| (c["title"].as_str().unwrap(), c["body"].as_str().unwrap()));
        match read_note(&object(&i["body"]), current) {
            Ok(note) => json!({"ok": {"title": note.title, "body": note.body}}),
            Err(message) => json!({"err": message}),
        }
    })
    .unwrap();
}

#[test]
fn a_task_is_read_like_the_legacy() {
    parity_kit::run("records_task", 0.0, |i| {
        match read_task(&object(&i["body"]), i["creating"].as_bool().unwrap()) {
            Ok(task) => {
                let mut out = Map::new();
                if let Some(title) = task.title {
                    out.insert("title".into(), json!(title));
                }
                if let Some(body) = task.body {
                    out.insert("body".into(), json!(body));
                }
                if let Some(status) = task.status {
                    out.insert("status".into(), json!(status));
                }
                if let Some(due) = task.due_on {
                    out.insert("dueOn".into(), json!(due));
                }
                if let Some(assignee) = task.assignee_id {
                    out.insert("assigneeId".into(), json!(assignee));
                }
                json!({"ok": out})
            }
            Err(message) => json!({"err": message}),
        }
    })
    .unwrap();
}

#[test]
fn a_meeting_is_read_like_the_legacy() {
    parity_kit::run("records_meeting", 0.0, |i| {
        let current = i["current"].as_object().map(|c| {
            (
                c["startTime"].as_str().unwrap(),
                c["endTime"].as_str().unwrap(),
            )
        });
        match read_meeting(
            &object(&i["body"]),
            i["creating"].as_bool().unwrap(),
            current,
        ) {
            Ok(meeting) => {
                let mut out = Map::new();
                let mut put = |name: &str, value: Option<String>| {
                    if let Some(value) = value {
                        out.insert(name.into(), json!(value));
                    }
                };
                put("title", meeting.title);
                put("heldOn", meeting.held_on);
                put("startTime", meeting.start_time);
                put("endTime", meeting.end_time);
                put("location", meeting.location);
                put("status", meeting.status);
                put("notes", meeting.notes);
                if let Some(list) = meeting.attendees {
                    out.insert("attendees".into(), serde_json::to_value(list).unwrap());
                }
                json!({"ok": out})
            }
            Err(message) => json!({"err": message}),
        }
    })
    .unwrap();
}

#[test]
fn a_meeting_is_upcoming_until_it_ends_on_the_institutions_clock() {
    parity_kit::run("records_phase", 0.0, |i| {
        let m = &i["meeting"];
        json!({"phase": phase_of(
            m["heldOn"].as_str().unwrap(),
            m["endTime"].as_str().unwrap(),
            m["status"].as_str().unwrap(),
            i["now"]["day"].as_str().unwrap(),
            i["now"]["time"].as_str().unwrap(),
        )})
    })
    .unwrap();
}

#[test]
fn a_body_is_tidied_like_the_legacy() {
    parity_kit::run("records_clean_body", 0.0, |i| {
        let max = usize::try_from(i["max"].as_i64().unwrap()).unwrap();
        json!({"out": i["input"].as_str().map_or(String::new(), |text| clean_body(text, max))})
    })
    .unwrap();
}
