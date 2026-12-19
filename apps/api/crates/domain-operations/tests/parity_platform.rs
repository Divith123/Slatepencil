//! A/B parity: the rules behind the integrations and workflows modules against the legacy
//! TypeScript (`packages/shared`, `legacy/src/workflows/simulate.ts`, the roster filter), which
//! `parity/gen/platform-rules.ts` ran on seeded input.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_operations::{
    integrations::{
        roster::read_filter,
        rules::{ClientInput, WebhookInput, client_problems, success_rate, webhook_problems},
    },
    workflows::{
        DecideInput, Decider, FlowInput, Person, RouteStep, StepInput, case_problems,
        flow_problems, may_decide_step, route_for, simulate_flow,
    },
};
use serde_json::{Value, json};

const EXACT: f64 = 0.0;

fn text(v: &Value, key: &str) -> String {
    v[key].as_str().unwrap().to_owned()
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap().to_owned())
        .collect()
}

fn optional(v: &Value) -> Option<String> {
    v.as_str().map(str::to_owned)
}

#[test]
fn keys_are_judged_like_the_legacy() {
    parity_kit::run("integrations_client_problems", EXACT, |i| {
        let input = ClientInput {
            name: text(i, "name"),
            description: text(i, "description"),
            scopes: strings(&i["scopes"]),
            expires_on: optional(&i["expiresOn"]),
        };
        json!(client_problems(&input, i["today"].as_str().unwrap()))
    })
    .unwrap();
}

#[test]
fn webhooks_are_judged_like_the_legacy() {
    parity_kit::run("integrations_webhook_problems", EXACT, |i| {
        let input = WebhookInput {
            name: text(i, "name"),
            url: text(i, "url"),
            events: strings(&i["events"]),
        };
        json!(webhook_problems(
            &input,
            i["allowInsecure"].as_bool().unwrap()
        ))
    })
    .unwrap();
}

#[test]
fn success_rates_agree() {
    parity_kit::run("integrations_success_rate", EXACT, |i| {
        json!(success_rate(
            i["delivered"].as_i64().unwrap(),
            i["failed"].as_i64().unwrap()
        ))
    })
    .unwrap();
}

fn steps(v: &Value) -> Vec<StepInput> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|s| StepInput {
            name: text(s, "name"),
            roles: strings(&s["roles"]),
            member_ids: strings(&s["memberIds"]),
            // A step written without a number is `NaN`, which a fixture holds as `null`.
            applies_from_amount: s["appliesFromAmount"].as_f64().unwrap_or(f64::NAN),
        })
        .collect()
}

fn flow(v: &Value) -> FlowInput {
    FlowInput {
        name: text(v, "name"),
        description: text(v, "description"),
        ask_amount: v["askAmount"].as_bool().unwrap(),
        escalate_after_hours: v["escalateAfterHours"].as_i64(),
        escalate_role: optional(&v["escalateRole"]),
        escalate_member_id: optional(&v["escalateMemberId"]),
        steps: steps(&v["steps"]),
    }
}

#[test]
fn flows_are_judged_like_the_legacy() {
    parity_kit::run("workflows_flow_problems", EXACT, |i| {
        json!(flow_problems(&flow(i)))
    })
    .unwrap();
}

#[test]
fn requests_are_judged_like_the_legacy() {
    parity_kit::run("workflows_case_problems", EXACT, |i| {
        json!(case_problems(
            i["title"].as_str().unwrap(),
            i["details"].as_str().unwrap(),
            i["amount"].as_f64(),
            i["askAmount"].as_bool().unwrap(),
        ))
    })
    .unwrap();
}

#[test]
fn routes_are_cut_like_the_legacy() {
    parity_kit::run("workflows_route_for", EXACT, |i| {
        serde_json::to_value(route_for(
            &flow(&i["flow"]),
            i["flowId"].as_str(),
            i["amount"].as_i64(),
        ))
        .unwrap()
    })
    .unwrap();
}

#[test]
fn deciders_are_chosen_like_the_legacy() {
    parity_kit::run("workflows_may_decide", EXACT, |i| {
        let step = RouteStep {
            name: text(&i["step"], "name"),
            roles: strings(&i["step"]["roles"]),
            member_ids: strings(&i["step"]["memberIds"]),
        };
        let (handed, earlier) = (strings(&i["handedTo"]), strings(&i["earlierApprovers"]));
        let escalations = i32::try_from(i["escalations"].as_i64().unwrap()).unwrap();
        json!(may_decide_step(&DecideInput {
            member: Decider {
                member_id: i["memberId"].as_str().unwrap(),
                role: i["role"].as_str().unwrap(),
            },
            step: &step,
            escalate_role: i["escalateRole"].as_str(),
            escalate_member_id: i["escalateMemberId"].as_str(),
            escalations,
            handed_to: &handed,
            requester_id: i["requesterId"].as_str(),
            earlier_approvers: &earlier,
        }))
    })
    .unwrap();
}

#[test]
fn simulations_agree_with_the_legacy() {
    parity_kit::run("workflows_simulate", EXACT, |i| {
        let team: Vec<Person> = i["team"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| Person {
                id: text(p, "id"),
                name: text(p, "name"),
                role: text(p, "role"),
            })
            .collect();
        serde_json::to_value(simulate_flow(
            &team,
            &flow(&i["flow"]),
            i["amount"].as_i64(),
            i["requesterId"].as_str(),
        ))
        .unwrap()
    })
    .unwrap();
}

#[test]
fn the_roster_filter_is_read_like_the_legacy() {
    parity_kit::run("roster_filter", EXACT, |i| {
        match read_filter(i["text"].as_str()) {
            Ok(filter) => json!({"ok": filter.to_json()}),
            Err(error) => json!({"err": error}),
        }
    })
    .unwrap();
}
