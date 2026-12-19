//! A/B parity: fee rules against `legacy/src/fees/{allocation,charge-status,refund-rules}.ts`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use domain_finance::fees::{
    Payable, allocate, charge_status, may_decide_refund, refundable_amount, total_balance,
    week_bounds,
};
use serde_json::{from_value, json};

const EXACT: f64 = 0.0;

fn payables(i: &serde_json::Value) -> Vec<Payable> {
    from_value(i["payables"].clone()).unwrap()
}

#[test]
fn allocate_matches() {
    parity_kit::run("fees_allocate", EXACT, |i| {
        json!(allocate(i["amount"].as_i64().unwrap(), &payables(i)))
    })
    .unwrap();
}

#[test]
fn total_balance_matches() {
    parity_kit::run("fees_total_balance", EXACT, |i| {
        json!(total_balance(&payables(i)))
    })
    .unwrap();
}

#[test]
fn charge_status_matches() {
    parity_kit::run("fees_charge_status", EXACT, |i| {
        json!(charge_status(
            i["net"].as_i64().unwrap(),
            i["paid"].as_i64().unwrap(),
            i["dueDate"].as_str().unwrap(),
            i["today"].as_str().unwrap()
        ))
    })
    .unwrap();
}

#[test]
fn refundable_amount_matches() {
    parity_kit::run("fees_refundable_amount", EXACT, |i| {
        json!(refundable_amount(
            i["received"].as_i64().unwrap(),
            i["approvedRefunds"].as_i64().unwrap()
        ))
    })
    .unwrap();
}

#[test]
fn may_decide_refund_matches() {
    parity_kit::run("fees_may_decide_refund", EXACT, |i| {
        json!(may_decide_refund(
            i["raisedById"].as_str(),
            i["deciderId"].as_str().unwrap()
        ))
    })
    .unwrap();
}

#[test]
fn week_bounds_matches() {
    parity_kit::run("fees_week_bounds", EXACT, |i| {
        json!(week_bounds(i["isoDate"].as_str().unwrap()))
    })
    .unwrap();
}
