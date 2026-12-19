//! Unit tests of transport's reading rules.

use std::collections::HashSet;

use serde_json::{Value, json};

use super::{direction, plan_stops, read_route, read_time, read_vehicle};

fn object(value: &Value) -> serde_json::Map<String, Value> {
    value.as_object().cloned().unwrap_or_default()
}

#[test]
fn a_vehicle_is_tidied_and_given_thirty_seats_unless_it_names_a_real_number() {
    let read = |capacity: Value| {
        read_vehicle(&object(
            &json!({"name": "Bus", "registrationNumber": "x", "capacity": capacity}),
        ))
        .map(|v| v.capacity)
    };
    assert_eq!(read(json!(45)), Ok(45));
    assert_eq!(read(json!("45")), Ok(45));
    assert_eq!(read(json!(" 7 ")), Ok(7));
    for odd in [
        json!(0),
        json!(1000),
        json!(2.5),
        json!("abc"),
        json!(""),
        json!(null),
        json!(true),
    ] {
        let expected = if odd == json!(true) { 1 } else { 30 };
        assert_eq!(read(odd.clone()), Ok(expected), "{odd}");
    }
}

#[test]
fn a_flag_that_is_not_a_boolean_is_the_default_one() {
    let bus = read_vehicle(&object(
        &json!({"name": "Bus", "registrationNumber": "x", "accessible": "yes", "active": 0}),
    ))
    .unwrap();
    assert!(!bus.accessible);
    assert!(bus.active);
}

#[test]
fn a_cut_never_leaves_half_of_an_emoji() {
    let name = format!("{}{}", "x".repeat(79), "😀");
    let bus = read_vehicle(&object(
        &json!({"name": "Bus", "registrationNumber": "x", "driverName": name}),
    ))
    .unwrap();
    assert_eq!(
        bus.driver_name,
        "x".repeat(79),
        "the legacy left a lone surrogate the database refuses"
    );
}

#[test]
fn a_route_fee_outside_the_range_is_nothing() {
    let fee = |value: Value| {
        read_route(&object(
            &json!({"name": "R", "code": "c", "monthlyFee": value}),
        ))
        .map(|r| r.monthly_fee)
    };
    assert_eq!(fee(json!(100_000_000)), Ok(100_000_000));
    assert_eq!(fee(json!(100_000_001)), Ok(0));
    assert_eq!(fee(json!(-1)), Ok(0));
    assert_eq!(fee(json!("2500")), Ok(2500));
}

#[test]
fn stops_are_read_at_most_forty_and_a_time_is_a_clock_or_nothing() {
    let asked = json!((0..45).map(|_| json!({})).collect::<Vec<_>>());
    assert_eq!(plan_stops(Some(&asked), &HashSet::new()).len(), 40);
    assert_eq!(plan_stops(Some(&json!("x")), &HashSet::new()), Vec::new());
    assert_eq!(plan_stops(None, &HashSet::new()), Vec::new());
    assert_eq!(read_time(Some(&json!("24:00"))), None);
    assert_eq!(read_time(Some(&json!("23:59"))).as_deref(), Some("23:59"));
    let have: HashSet<String> = ["s1".to_owned()].into();
    let plan = plan_stops(Some(&json!([{"id": "s1"}, {"id": "s1"}])), &have);
    assert_eq!(plan[0].id.as_deref(), Some("s1"));
    assert_eq!(
        plan[1].id.as_deref(),
        Some("s1"),
        "the legacy did not refuse a repeated id either"
    );
}

#[test]
fn a_trip_is_a_pickup_unless_it_says_drop() {
    assert_eq!(direction(Some(&json!("drop"))), "drop");
    assert_eq!(direction(Some(&json!("pickup"))), "pickup");
    assert_eq!(direction(Some(&json!(5))), "pickup");
    assert_eq!(direction(None), "pickup");
}
