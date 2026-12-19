//! A/B parity: scholarship rules against `legacy/src/scholarships/plan.ts` and
//! `packages/shared/src/scholarships/scholarships.ts`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use domain_finance::scholarships::{
    PlanCharge, PlanLimits, PlanScheme, SchemeInput, may_decide_award, normalize_charge_names,
    plan_adjustments, scheme_problems,
};
use serde_json::{from_value, json};

const EXACT: f64 = 0.0;

#[test]
fn plan_adjustments_matches() {
    parity_kit::run("scholarships_plan", EXACT, |i| {
        let scheme: PlanScheme = from_value(i["scheme"].clone()).unwrap();
        let charges: Vec<PlanCharge> = from_value(i["charges"].clone()).unwrap();
        let limits = PlanLimits {
            allowance: i["limits"]["allowance"].as_i64(),
            room: i["limits"]["room"].as_i64(),
        };
        json!(plan_adjustments(&scheme, &charges, limits))
    })
    .unwrap();
}

#[test]
fn scheme_problems_match() {
    parity_kit::run("scholarships_scheme_problems", EXACT, |i| {
        let input: SchemeInput = from_value(i["input"].clone()).unwrap();
        json!(scheme_problems(&input))
    })
    .unwrap();
}

#[test]
fn charge_names_are_normalised_alike() {
    parity_kit::run("scholarships_normalize_charge_names", EXACT, |i| {
        let names: Vec<String> = from_value(i["names"].clone()).unwrap();
        json!(normalize_charge_names(&names))
    })
    .unwrap();
}

#[test]
fn may_decide_award_matches() {
    parity_kit::run("scholarships_may_decide", EXACT, |i| {
        json!(may_decide_award(
            i["raisedById"].as_str(),
            i["deciderId"].as_str().unwrap()
        ))
    })
    .unwrap();
}
