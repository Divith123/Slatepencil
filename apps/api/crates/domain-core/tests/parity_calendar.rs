//! A/B parity: the calendar rules against `packages/shared/src/calendar/*.ts`, 200 seeds each.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use domain_core::calendar::{
    DateFormat, Moment, TimeWindow, covers_moment, date_order, days_of_mask, describe_window,
    format_date_as, is_clock, is_day, mask_of_days, on_weekdays, read_date_format, weekday_of,
    weekdays_label, window_problems,
};
use serde_json::{Value, from_value, json};

const EXACT: f64 = 0.0;

fn s(i: &Value, key: &str) -> String {
    i[key].as_str().unwrap_or_default().to_owned()
}

fn mask(i: &Value) -> Option<i64> {
    i["mask"].as_i64()
}

fn format(i: &Value) -> DateFormat {
    from_value(i["format"].clone()).unwrap()
}

fn window(i: &Value) -> TimeWindow {
    from_value(i["window"].clone()).unwrap()
}

#[test]
fn is_day_matches() {
    parity_kit::run("calendar_is_day", EXACT, |i| json!(is_day(&s(i, "value")))).unwrap();
}

#[test]
fn is_clock_matches() {
    parity_kit::run("calendar_is_clock", EXACT, |i| {
        json!(is_clock(&s(i, "value")))
    })
    .unwrap();
}

#[test]
fn weekday_of_matches() {
    parity_kit::run("calendar_weekday_of", EXACT, |i| {
        json!(weekday_of(&s(i, "day")))
    })
    .unwrap();
}

#[test]
fn on_weekdays_matches() {
    parity_kit::run("calendar_on_weekdays", EXACT, |i| {
        json!(on_weekdays(mask(i), &s(i, "day")))
    })
    .unwrap();
}

#[test]
fn weekdays_label_matches() {
    parity_kit::run("calendar_weekdays_label", EXACT, |i| {
        json!(weekdays_label(mask(i)))
    })
    .unwrap();
}

#[test]
fn days_of_mask_matches() {
    parity_kit::run("calendar_days_of_mask", EXACT, |i| {
        json!(days_of_mask(mask(i)))
    })
    .unwrap();
}

#[test]
fn mask_of_days_matches() {
    parity_kit::run("calendar_mask_of_days", EXACT, |i| {
        let days: Vec<u32> = from_value(i["days"].clone()).unwrap();
        json!(mask_of_days(&days))
    })
    .unwrap();
}

#[test]
fn covers_moment_matches() {
    parity_kit::run("calendar_covers_moment", EXACT, |i| {
        let now: Moment = from_value(i["now"].clone()).unwrap();
        json!(covers_moment(&window(i), &now))
    })
    .unwrap();
}

#[test]
fn describe_window_matches() {
    parity_kit::run("calendar_describe_window", EXACT, |i| {
        let f = format(i);
        json!(describe_window(&window(i), |day| format_date_as(
            Some(day),
            f
        )))
    })
    .unwrap();
}

#[test]
fn window_problems_matches() {
    parity_kit::run("calendar_window_problems", EXACT, |i| {
        json!(window_problems(&window(i)))
    })
    .unwrap();
}

#[test]
fn format_date_as_matches() {
    parity_kit::run("calendar_format_date_as", EXACT, |i| {
        json!(format_date_as(i["iso"].as_str(), format(i)))
    })
    .unwrap();
}

#[test]
fn date_order_matches() {
    parity_kit::run("calendar_date_order", EXACT, |i| {
        json!(date_order(format(i)))
    })
    .unwrap();
}

#[test]
fn read_date_format_matches() {
    parity_kit::run("calendar_read_date_format", EXACT, |i| {
        json!(read_date_format(i["value"].as_str()))
    })
    .unwrap();
}
