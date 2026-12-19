//! A/B parity: the forms rules against `packages/shared/src/forms/*.ts` and the API's
//! `readQuestions`, with the legacy functions run on seeded inputs (`parity/gen/forms.ts`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_operations::forms::{
    FormInput, Question, RecipientState, ResponseFact, answer_problems, answer_text, asks_consent,
    clean_answers, form_problems, publish_problems, read_questions, recipient_state, summarise,
};
use serde_json::{Value, json};

fn questions(value: &Value) -> Vec<Question> {
    serde_json::from_value(value.clone()).unwrap()
}

#[test]
fn a_form_is_judged_as_the_legacy_judged_it() {
    parity_kit::run("forms_problems", 0.0, |i| {
        let input: FormInput = serde_json::from_value(i.clone()).unwrap();
        json!({
            "problems": form_problems(&input),
            "publish": publish_problems(&input),
            "asks": asks_consent(input.kind, &input.consent_text),
        })
    })
    .unwrap();
}

#[test]
fn questions_from_a_screen_are_read_as_the_legacy_read_them() {
    parity_kit::run("forms_read_questions", 0.0, |i| {
        match read_questions(i["raw"].as_array().unwrap()) {
            Ok(kept) => json!({"ok": kept}),
            Err(message) => json!({"err": message}),
        }
    })
    .unwrap();
}

#[test]
fn answers_are_judged_kept_and_read_as_the_legacy_did() {
    parity_kit::run("forms_answers", 0.0, |i| {
        let asked = questions(&i["questions"]);
        let problems: Vec<Value> = answer_problems(&asked, &i["answers"])
            .into_iter()
            .map(|p| json!({"id": p.id, "message": p.message}))
            .collect();
        let given = i["answers"].as_object();
        json!({
            "problems": problems,
            "cleaned": given.map(|_| Value::Object(clean_answers(&asked, &i["answers"]))),
            "texts": given.map(|g| asked.iter().map(|q| answer_text(q.kind, g.get(&q.id))).collect::<Vec<_>>()),
        })
    })
    .unwrap();
}

#[test]
fn the_totals_are_added_up_as_the_legacy_added_them() {
    parity_kit::run("forms_summary", 0.0, |i| {
        let asked = questions(&i["questions"]);
        let responses = i["responses"].as_array().unwrap();
        json!({"totals": summarise(&asked, responses)})
    })
    .unwrap();
}

#[test]
fn a_recipient_stands_where_the_legacy_put_them() {
    parity_kit::run("forms_state", 0.0, |i| {
        let response = i["response"].as_object().map(|r| ResponseFact {
            version: i32::try_from(r["version"].as_i64().unwrap()).unwrap(),
            consent: r["consent"].as_str(),
        });
        let state: RecipientState = recipient_state(
            i["asksConsent"].as_bool().unwrap(),
            i["anonymous"].as_bool().unwrap(),
            i32::try_from(i["consentVersion"].as_i64().unwrap()).unwrap(),
            i["responded"].as_bool().unwrap(),
            response,
        );
        json!({"state": state.as_str()})
    })
    .unwrap();
}
