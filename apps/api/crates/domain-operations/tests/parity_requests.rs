//! A/B parity: the requests rules against `packages/shared/src/requests` and the API's calendar
//! helpers, with the legacy functions run on seeded inputs (`parity/gen/requests.ts`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_operations::requests::{
    Outcome, is_open, is_overdue, is_working_day, parse_iso_date, request_label, service_days_of,
    status_label, type_info,
};
use serde_json::{Value, json};

fn text(i: &Value, name: &str) -> String {
    i[name].as_str().unwrap().to_owned()
}

#[test]
fn the_types_their_service_times_and_the_states_are_the_same() {
    parity_kit::run("requests_types", 0.0, |i| {
        let info = type_info(&text(i, "type")).unwrap();
        let status = text(i, "status");
        json!({
            "info": {
                "label": info.label,
                "hint": info.hint,
                "serviceDays": info.service_days,
                "outcome": if info.outcome == Outcome::Decide { "decide" } else { "resolve" },
                "needsStudent": info.needs_student,
                "needsDates": info.needs_dates,
                "confidential": info.confidential,
            },
            "days": service_days_of(info, &text(i, "priority")),
            "open": is_open(&status),
            "overdue": is_overdue(&status, &text(i, "due"), &text(i, "today")),
            "label": request_label(i["number"].as_i64().unwrap()),
            "statusLabel": status_label(&status),
        })
    })
    .unwrap();
}

#[test]
fn a_working_day_and_a_date_are_read_the_same() {
    parity_kit::run("requests_leave", 0.0, |i| {
        let week: Vec<String> = i["week"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d.as_str().unwrap().to_owned())
            .collect();
        let day = text(i, "day");
        json!({
            "working": is_working_day(&day, &week, &text(i, "saturdayOff")),
            "parsed": parse_iso_date(&day),
        })
    })
    .unwrap();
}
