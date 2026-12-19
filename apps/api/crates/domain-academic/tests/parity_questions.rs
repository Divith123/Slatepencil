//! A/B parity: the question-bank rules against `packages/shared/src/questions/questions.ts` and
//! `legacy/src/questions/draw.ts`, run on 200 seeded inputs.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_academic::questions::{
    BlueprintRule, Difficulty, DrawCandidate, OptionFields, QuestionFields, blueprint_problems,
    draw_paper, meets_rule, normalize_tags, question_problems,
};
use serde_json::{Value, json};

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap().to_owned())
        .collect()
}

fn rules(v: &Value) -> Vec<BlueprintRule> {
    serde_json::from_value(v.clone()).unwrap()
}

fn problems(f: &Value) -> Value {
    let tags = strings(&f["tags"]);
    let options: Vec<OptionFields<'_>> = f["options"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| OptionFields {
            text: o["text"].as_str().unwrap(),
            correct: o["correct"].as_bool().unwrap(),
        })
        .collect();
    json!(question_problems(&QuestionFields {
        stem: f["stem"].as_str().unwrap(),
        explanation: f["explanation"].as_str().unwrap(),
        tags: &tags,
        marks: f["marks"].as_i64().unwrap(),
        options: &options,
    }))
}

fn draw(i: &Value) -> Value {
    let pool: Vec<DrawCandidate> = i["pool"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| DrawCandidate {
            question_id: c["questionId"].as_str().unwrap().to_owned(),
            version_id: c["versionId"].as_str().unwrap().to_owned(),
            version: i32::try_from(c["version"].as_i64().unwrap()).unwrap(),
            tags: strings(&c["tags"]),
            difficulty: Difficulty::parse(c["difficulty"].as_str().unwrap()).unwrap(),
            marks: i32::try_from(c["marks"].as_i64().unwrap()).unwrap(),
        })
        .collect();
    let drawn = draw_paper(&pool, &rules(&i["rules"]), i["seed"].as_str().unwrap());
    json!({
        "picked": drawn.picked.iter().map(|p| p.version_id.clone()).collect::<Vec<_>>(),
        "shortfalls": drawn.shortfalls.iter()
            .map(|s| json!({"rule": s.rule, "wanted": s.wanted, "found": s.found}))
            .collect::<Vec<_>>(),
    })
}

#[test]
fn tags_problems_rules_and_draws_follow_the_legacy() {
    parity_kit::run("questions_rules", 0.0, |i| {
        match i["op"].as_str().unwrap() {
            "tags" => json!(normalize_tags(&strings(&i["tags"]))),
            "problems" => problems(&i["fields"]),
            "blueprint" => json!(blueprint_problems(&rules(&i["rules"]))),
            "meets" => {
                let q = &i["question"];
                let rule: BlueprintRule = serde_json::from_value(i["rule"].clone()).unwrap();
                json!(meets_rule(
                    &strings(&q["tags"]),
                    Difficulty::parse(q["difficulty"].as_str().unwrap()).unwrap(),
                    &rule
                ))
            }
            _ => draw(i),
        }
    })
    .unwrap();
}
