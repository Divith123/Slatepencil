//! A/B parity: transport's reading rules against `legacy/src/transport`, which
//! `parity/gen/transport.ts` ran on seeded inputs (names of the wrong type, numbers written as text,
//! fees past the largest, stop lists with ids of other routes, times that only look like times).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::collections::HashSet;

use domain_campus::transport::{plan_stops, read_route, read_vehicle};
use serde_json::{Value, json};

fn object(v: &Value) -> serde_json::Map<String, Value> {
    v.as_object().unwrap().clone()
}

#[test]
fn a_vehicle_is_read_from_a_request_alike() {
    parity_kit::run("transport_read_vehicle", 0.0, |i| {
        match read_vehicle(&object(&i["input"])) {
            Ok(v) => json!({
                "name": v.name,
                "registrationNumber": v.registration_number,
                "capacity": v.capacity,
                "driverName": v.driver_name,
                "driverPhone": v.driver_phone,
                "attendantName": v.attendant_name,
                "accessible": v.accessible,
                "active": v.active,
            }),
            Err(error) => json!({"error": error}),
        }
    })
    .unwrap();
}

#[test]
fn a_route_is_read_from_a_request_alike() {
    parity_kit::run("transport_read_route", 0.0, |i| {
        match read_route(&object(&i["input"])) {
            Ok(r) => json!({
                "name": r.name,
                "code": r.code,
                "vehicleId": r.vehicle_id,
                "monthlyFee": r.monthly_fee,
                "active": r.active,
            }),
            Err(error) => json!({"error": error}),
        }
    })
    .unwrap();
}

#[test]
fn a_routes_stops_are_planned_alike() {
    parity_kit::run("transport_write_stops", 0.0, |i| {
        let have: HashSet<String> = i["have"]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| id.as_str().unwrap().to_owned())
            .collect();
        let plan = plan_stops(Some(&i["asked"]), &have);
        let kept: Vec<&str> = plan.iter().filter_map(|stop| stop.id.as_deref()).collect();
        let mut ops = vec![json!({"op": "delete", "route": "route-1", "kept": kept})];
        for stop in &plan {
            let values = json!({
                "name": stop.name,
                "position": stop.position,
                "pickupTime": stop.pickup_time,
                "dropTime": stop.drop_time,
            });
            if let Some(id) = &stop.id {
                ops.push(json!({"op": "update", "id": id, "values": values}));
            } else {
                let mut values = values;
                values["workspaceId"] = json!("w-1");
                values["routeId"] = json!("route-1");
                ops.push(json!({"op": "insert", "values": values}));
            }
        }
        Value::Array(ops)
    })
    .unwrap();
}
