//! A/B parity: the year rules against `legacy/src/academic/*.ts`, with the legacy functions run
//! on seeded inputs.
//!
//! One deliberate difference, held here so it cannot widen: the legacy `dateOf` accepted days that
//! do not exist (`2026-02-30`, `2026-04-31`, through JavaScript's lenient `Date.parse`) and the
//! database then refused them with a 500. Those are refused up front now, with the same sentence.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_academic::years::{
    assert_ordered, assert_within, label, read_date, start_month_of, working_week_of, year_after,
    year_containing, year_name,
};
use serde_json::{Value, json};

#[test]
fn year_names_and_the_year_to_offer_are_the_same() {
    parity_kit::run("academic_year_span", 0.0, |i| {
        let (a, b) = (i["a"].as_str().unwrap(), i["b"].as_str().unwrap());
        let span =
            |y: Option<domain_academic::years::YearSpan>| serde_json::to_value(y.unwrap()).unwrap();
        match i["kind"].as_str().unwrap() {
            "name" => json!({"name": year_name(a, b)}),
            "month" => json!({"month": start_month_of(a)}),
            "containing" => span(year_containing(a, b)),
            _ => span(year_after(a)),
        }
    })
    .unwrap();
}

#[test]
fn dates_are_read_the_same_except_days_that_do_not_exist() {
    let mut refused_that_legacy_took = 0;
    parity_kit::run("academic_date_of", 0.0, |i| {
        let read = read_date(Some(&i["value"]));
        if i["real"].as_bool().unwrap() {
            return match read {
                Some(day) => json!({"real": true, "ok": day}),
                None => json!({"real": true, "err": "X is not a valid date."}),
            };
        }
        // Not a day that exists: Rust must refuse it, whatever the legacy did.
        assert!(read.is_none(), "{} was accepted", i["value"]);
        if i["legacyAccepts"].as_bool().unwrap() {
            refused_that_legacy_took += 1;
        }
        json!({"real": false, "legacyAccepts": i["legacyAccepts"]})
    })
    .unwrap();
    assert!(
        refused_that_legacy_took > 0,
        "the fixture must hold days the legacy wrongly took"
    );
}

#[test]
fn names_are_cleaned_and_measured_the_same() {
    parity_kit::run("academic_label", 0.0, |i| {
        match label(
            Some(&i["value"]),
            usize::try_from(i["max"].as_u64().unwrap()).unwrap(),
            "F",
        ) {
            Ok(text) => json!({"ok": text}),
            Err(message) => json!({"err": message}),
        }
    })
    .unwrap();
}

#[test]
fn ranges_are_checked_the_same() {
    parity_kit::run("academic_ranges", 0.0, |i| {
        let (a, b, c) = (
            i["a"].as_str().unwrap(),
            i["b"].as_str().unwrap(),
            i["c"].as_str().unwrap(),
        );
        let run = |r: Result<(), String>| match r {
            Ok(()) => json!({"ok": true}),
            Err(message) => json!({"err": message}),
        };
        json!({
            "ordered": run(assert_ordered(a, b)),
            "within": run(assert_within(c, a, b, "Term start date")),
        })
    })
    .unwrap();
}

#[test]
fn the_working_week_is_read_the_same() {
    parity_kit::run("academic_working_week", 0.0, |i| {
        let value: Option<&Value> = i.get("value");
        json!({"week": working_week_of(value)})
    })
    .unwrap();
}
