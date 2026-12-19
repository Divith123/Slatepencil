//! A/B parity: the payroll rules against `legacy/src/payroll/payroll-shared.ts` and
//! `legacy/src/shared/utils/calendar.ts`, which `parity/gen/payroll.ts` ran on 200 seeds.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use domain_core::text::{is_js_space, js_number};
use domain_finance::payroll::{
    PayCalendar, PayPeriod, is_working_day, month_range, parse_amount, parse_label, parse_period,
    per_diem, staff_name, week_day_id, working_days_between,
};
use serde_json::{Value, json};

const EXACT: f64 = 0.0;

fn number(value: Option<&Value>) -> Option<f64> {
    value.and_then(Value::as_f64)
}

/// JavaScript's `Number(value)` for what the fixture holds.
fn js(value: Option<&Value>) -> f64 {
    match value {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => js_number(s.trim_matches(is_js_space)).unwrap_or(f64::NAN),
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Null) => 0.0,
        _ => f64::NAN,
    }
}

#[test]
fn the_period_and_its_month_match() {
    parity_kit::run("payroll_period", EXACT, |i| {
        match parse_period(number(i.get("year")), number(i.get("month"))) {
            Ok(period) => {
                let (from, to) = month_range(&period);
                json!({"ok": {"year": period.year(), "month": period.month()}, "range": {"from": from, "to": to}})
            }
            Err(error) => json!({"err": error.to_string()}),
        }
    })
    .unwrap();
}

#[test]
fn working_days_and_the_value_of_one_match() {
    parity_kit::run("payroll_working_days", EXACT, |i| {
        let c = &i["calendar"];
        let calendar = PayCalendar {
            working_week: c["workingWeek"]
                .as_array()
                .unwrap()
                .iter()
                .map(|d| d.as_str().unwrap().to_owned())
                .collect(),
            saturday_off: c["saturdayOff"].as_str().unwrap().to_owned(),
        };
        let period = PayPeriod::new(i["year"].as_i64().unwrap(), i["month"].as_i64().unwrap()).unwrap();
        json!({
            "open": is_working_day(i["day"].as_str().unwrap(), &calendar),
            "weekday": week_day_id(i["day"].as_str().unwrap()),
            "days": working_days_between(&calendar, i["from"].as_str().unwrap(), i["to"].as_str().unwrap()),
            "perDiem": per_diem(i["basic"].as_i64().unwrap(), &calendar, &period),
        })
    })
    .unwrap();
}

#[test]
fn labels_amounts_and_names_match() {
    parity_kit::run("payroll_text", EXACT, |i| {
        let label = parse_label(
            i["label"].as_str().unwrap_or(""),
            usize::try_from(i["max"].as_i64().unwrap()).unwrap(),
        );
        let amount = parse_amount(js(i.get("amount")), "the claim");
        let said = |r: Result<String, String>| match r {
            Ok(v) => json!({"ok": v}),
            Err(e) => json!({"err": e}),
        };
        json!({
            "label": said(label.map_err(|e| e.to_string())),
            "amount": match amount {
                Ok(v) => json!({"ok": v}),
                Err(e) => json!({"err": e.to_string()}),
            },
            "name": staff_name(i["first"].as_str().unwrap(), i["last"].as_str().unwrap()),
        })
    })
    .unwrap();
}
