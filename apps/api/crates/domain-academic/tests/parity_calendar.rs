//! A/B parity: the rules for the school's own calendar entries against
//! `legacy/src/calendar/entry-rules.ts`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_academic::calendar::{EntryFields, EntryInput, Time, read_range, settle_entry};
use serde_json::{Value, json};

fn text(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).map(str::to_owned)
}

fn time(v: &Value, key: &str) -> Time {
    match v.get(key) {
        None => Time::Keep,
        Some(Value::Null) => Time::Clear,
        Some(t) => Time::Set(t.as_str().unwrap().to_owned()),
    }
}

fn fields(v: &Value) -> EntryFields {
    EntryFields {
        title: text(v, "title").unwrap(),
        kind: text(v, "type").unwrap(),
        start_date: text(v, "startDate").unwrap(),
        end_date: text(v, "endDate").unwrap(),
        start_time: text(v, "startTime"),
        end_time: text(v, "endTime"),
        location: text(v, "location").unwrap(),
        audience: text(v, "audience").unwrap(),
        description: text(v, "description").unwrap(),
    }
}

#[test]
fn an_entry_is_settled_the_same() {
    parity_kit::run("calendar_settle_entry", 0.0, |i| {
        let current = (!i["current"].is_null()).then(|| fields(&i["current"]));
        let input = &i["input"];
        let wanted = EntryInput {
            title: text(input, "title"),
            kind: text(input, "type"),
            start_date: text(input, "startDate"),
            end_date: text(input, "endDate"),
            start_time: time(input, "startTime"),
            end_time: time(input, "endTime"),
            location: text(input, "location"),
            audience: text(input, "audience"),
            description: text(input, "description"),
        };
        match settle_entry(current.as_ref(), &wanted) {
            Ok(e) => json!({"ok": {
                "title": e.title, "type": e.kind, "startDate": e.start_date, "endDate": e.end_date,
                "startTime": e.start_time, "endTime": e.end_time, "location": e.location,
                "audience": e.audience, "description": e.description,
            }}),
            Err(message) => json!({"err": message}),
        }
    })
    .unwrap();
}

#[test]
fn a_range_is_read_the_same() {
    parity_kit::run("calendar_read_range", 0.0, |i| {
        match read_range(i["from"].as_str().unwrap(), i["to"].as_str().unwrap()) {
            Ok((from, to)) => json!({"ok": {"from": from, "to": to}}),
            Err(message) => json!({"err": message}),
        }
    })
    .unwrap();
}
