//! A/B parity: the rollover rules against `legacy/src/rollover/{plan.ts,rollover.service.ts}`, which
//! `parity/gen/academic-rollover.ts` ran (the service's real `resolve` and `describe`) on seeded
//! registers: class orders, default destinations, plans read from bodies, plans resolved and previewed.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use domain_academic::rollover::{
    ClassInfo, Drafts, Resolved, Sitter, State, default_destinations, in_order, preview, read_plan,
    resolve, units_of,
};
use serde_json::{Value, from_value, json};

const EXACT: f64 = 0.0;

#[test]
fn class_order_matches() {
    parity_kit::run("rollover_in_order", EXACT, |i| {
        let classes: Vec<ClassInfo> = from_value(i["classes"].clone()).unwrap();
        json!(
            in_order(&classes)
                .iter()
                .map(|c| c.id.as_str())
                .collect::<Vec<_>>()
        )
    })
    .unwrap();
}

#[test]
fn groups_and_default_destinations_match() {
    parity_kit::run("rollover_defaults", EXACT, |i| {
        let classes = in_order(&from_value::<Vec<ClassInfo>>(i["classes"].clone()).unwrap());
        let sitters: Vec<Sitter> = from_value(i["sitters"].clone()).unwrap();
        let units = units_of(&sitters, &classes);
        let defaults = default_destinations(i["type"].as_str().unwrap(), &classes, &units);
        json!({"units": units, "defaults": defaults})
    })
    .unwrap();
}

fn by_key<T: serde::Serialize>(list: impl IntoIterator<Item = (String, T)>) -> Value {
    let mut list: Vec<(String, T)> = list.into_iter().collect();
    list.sort_by(|a, b| a.0.cmp(&b.0));
    json!(list)
}

#[test]
fn plans_are_read_like_the_legacy() {
    parity_kit::run("rollover_read_plan", EXACT, |i| {
        match read_plan(&i["body"]) {
            Err(error) => json!({"error": error}),
            Ok(plan) => json!({
                "moves": by_key(plan.moves),
                "exceptions": by_key(plan.exceptions),
            }),
        }
    })
    .unwrap();
}

#[test]
fn plans_are_resolved_and_previewed_like_the_legacy() {
    parity_kit::run("rollover_resolve", EXACT, |i| {
        let state = State {
            classes: from_value(i["state"]["classes"].clone()).unwrap(),
            capacities: from_value::<Vec<(String, i64)>>(i["state"]["capacities"].clone())
                .unwrap()
                .into_iter()
                .collect(),
            sitters: from_value(i["state"]["sitters"].clone()).unwrap(),
        };
        let resolved = match read_plan(&i["body"]) {
            Ok(plan) => resolve(&state, &plan),
            Err(problem) => Resolved {
                problems: vec![problem],
                units: Vec::new(),
                results: Vec::new(),
            },
        };
        let shown = preview(
            &state,
            &resolved,
            Drafts {
                year_name: i["yearName"].as_str().unwrap(),
                count: i["drafts"].as_i64().unwrap(),
            },
        );
        json!({
            "problems": resolved.problems,
            "results": resolved.results.iter().map(|(s, o)| json!({"id": s.id, "result": o})).collect::<Vec<_>>(),
            "preview": shown,
        })
    })
    .unwrap();
}
