//! A/B parity: the timetable's day, date and time rules against `legacy/src/timetable/rules/*.ts`
//! and `legacy/src/shared/utils/calendar.ts`, run on 200 seeded inputs each.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_academic::timetable::{
    DayPlan, Span, day_index, from_minutes, overlaps, parse_day, parse_iso_date, parse_time,
    plan_day, teaching_days, to_minutes, week_day_of,
};
use serde_json::{Value, json};

fn text(v: &Value) -> &str {
    v.as_str().unwrap()
}

fn span(v: &Value) -> Span {
    Span {
        start_time: text(&v["startTime"]).to_owned(),
        end_time: text(&v["endTime"]).to_owned(),
    }
}

#[test]
fn days_are_read_the_same() {
    parity_kit::run("timetable_days", 0.0, |i| match text(&i["op"]) {
        "teachingDays" => {
            let week: Vec<&str> = i["week"].as_array().unwrap().iter().map(text).collect();
            json!({"ok": teaching_days(&week)})
        }
        "parseDay" => json!({"ok": parse_day(text(&i["day"]))}),
        _ => json!({"ok": day_index(text(&i["day"])).map_or(-1, |n| i64::try_from(n).unwrap())}),
    })
    .unwrap();
}

#[test]
fn dates_are_read_the_same() {
    parity_kit::run("timetable_dates", 0.0, |i| {
        let date = parse_iso_date(text(&i["date"]));
        json!({"date": date, "day": date.and_then(week_day_of)})
    })
    .unwrap();
}

#[test]
fn times_and_days_are_laid_out_the_same() {
    parity_kit::run("timetable_time", 0.0, |i| match text(&i["op"]) {
        "parseTime" => json!({"ok": parse_time(text(&i["text"]))}),
        "minutes" => {
            let minutes = to_minutes(text(&i["time"]));
            json!({"ok": [minutes, from_minutes(minutes)]})
        }
        "overlaps" => json!({"ok": overlaps(&span(&i["a"]), &span(&i["b"]))}),
        _ => {
            let plan = &i["plan"];
            let laid = plan_day(&DayPlan {
                start: text(&plan["start"]).to_owned(),
                lesson_minutes: plan["lessonMinutes"].as_i64().unwrap(),
                lessons: plan["lessons"].as_i64().unwrap(),
                break_after: plan["breakAfter"].as_i64(),
                break_minutes: plan["breakMinutes"].as_i64(),
            });
            json!({"ok": laid.map(|periods| periods.iter().map(|p| json!({
                "name": p.name, "startTime": p.start_time, "endTime": p.end_time, "isBreak": p.is_break,
            })).collect::<Vec<_>>())})
        }
    })
    .unwrap();
}
