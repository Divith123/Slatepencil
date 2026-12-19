//! A/B parity: the curriculum rules against `packages/shared/src/curriculum/curriculum.ts`, run on
//! 200 seeded inputs.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::collections::HashSet;

use domain_academic::curriculum::{
    Progress, TopicInput, UnitInput, percent_of, plan_problems, progress_of, sum_progress,
};
use serde_json::{Value, json};

fn unit(v: &Value) -> UnitInput {
    UnitInput {
        title: v["title"].as_str().unwrap().to_owned(),
        topics: v["topics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| TopicInput {
                lineage: t["lineage"].as_str().map(str::to_owned),
                title: t["title"].as_str().unwrap().to_owned(),
                outcomes: t["outcomes"].as_str().unwrap().to_owned(),
                planned_by: t["plannedBy"].as_str().map(str::to_owned),
                lessons: t["lessons"].as_i64().unwrap(),
            })
            .collect(),
    }
}

fn progress_json(p: &Progress) -> Value {
    json!({"total": p.total, "covered": p.covered, "behind": p.behind, "due": p.due})
}

#[test]
fn plans_and_progress_are_judged_the_same() {
    parity_kit::run("curriculum_rules", 0.0, |i| {
        match i["op"].as_str().unwrap() {
            "plan" => {
                let units: Vec<UnitInput> =
                    i["units"].as_array().unwrap().iter().map(unit).collect();
                json!({"ok": plan_problems(&units)})
            }
            "percent" => {
                json!({"ok": percent_of(i["part"].as_i64().unwrap(), i["whole"].as_i64().unwrap())})
            }
            _ => {
                let topics: Vec<(&str, Option<&str>)> = i["topics"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|t| (t["lineage"].as_str().unwrap(), t["plannedBy"].as_str()))
                    .collect();
                let covered: HashSet<&str> = i["covered"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|c| c.as_str().unwrap())
                    .collect();
                let one = progress_of(&topics, &covered, i["today"].as_str().unwrap());
                json!({"ok": [progress_json(&one), progress_json(&sum_progress(&[one, one]))]})
            }
        }
    })
    .unwrap();
}
