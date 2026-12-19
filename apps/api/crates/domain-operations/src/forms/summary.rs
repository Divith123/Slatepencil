//! Totals for each question over the answers given.

use serde::Serialize;
use serde_json::Value;

use super::{
    answers::js_string,
    model::{Question, QuestionType, limits},
};
use domain_core::text::is_js_space;

const SAMPLES: usize = 5;

/// The answers to one question added up.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionSummary {
    /// The question.
    pub id: String,
    /// Its latest wording.
    pub label: String,
    /// What it takes.
    #[serde(rename = "type")]
    pub kind: QuestionType,
    /// How many answered it.
    pub answered: usize,
    /// How many chose each option, for `choice`, `multi`, `yesNo` and `rating`.
    pub choices: Vec<Choice>,
    /// For `number` and `rating`.
    #[serde(serialize_with = "super::model::whole_if_whole")]
    pub average: Option<f64>,
    /// The newest answers, for `text` and `longText`.
    pub samples: Vec<String>,
}

/// How many chose one option.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Choice {
    /// The option as worded. The legacy counted whatever was stored under a key, so an answer that
    /// is not text (it cannot be given through the API) is counted as what it is.
    pub option: Value,
    /// How many chose it.
    pub count: usize,
}

fn is_blank(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(text) => text.trim_matches(is_js_space).is_empty(),
        Value::Array(items) => items.is_empty(),
        _ => false,
    }
}

/// JavaScript's `Math.round`: halves go up.
fn js_round(x: f64) -> f64 {
    let floor = x.floor();
    if x - floor >= 0.5 { floor + 1.0 } else { floor }
}

fn count(counts: &mut Vec<Choice>, option: Value) {
    if let Some(found) = counts.iter_mut().find(|c| c.option == option) {
        found.count += 1;
    } else {
        counts.push(Choice { option, count: 1 });
    }
}

fn summarise_one(question: &Question, responses: &[Value]) -> QuestionSummary {
    let values: Vec<&Value> = responses
        .iter()
        .filter_map(|answers| answers.get(&question.id))
        .filter(|value| !is_blank(value))
        .collect();
    let mut choices: Vec<Choice> = match question.kind {
        QuestionType::YesNo => ["Yes", "No"].map(String::from).to_vec(),
        QuestionType::Rating => (1..=limits::RATING_MAX).map(|n| n.to_string()).collect(),
        _ => question.options.clone(),
    }
    .into_iter()
    .map(|option| Choice {
        option: Value::String(option),
        count: 0,
    })
    .collect();
    let counted = matches!(
        question.kind,
        QuestionType::Choice | QuestionType::Multi | QuestionType::YesNo | QuestionType::Rating
    );
    if counted {
        for value in &values {
            let picked: Vec<Value> = match (question.kind, value) {
                (QuestionType::YesNo, v) => {
                    vec![Value::from(if **v == Value::Bool(true) {
                        "Yes"
                    } else {
                        "No"
                    })]
                }
                (_, Value::Array(items)) => items.clone(),
                (_, v) => vec![Value::String(js_string(v))],
            };
            for option in picked {
                count(&mut choices, option);
            }
        }
    }
    let numbers: Vec<f64> = values.iter().filter_map(|v| v.as_f64()).collect();
    let average = (matches!(question.kind, QuestionType::Number | QuestionType::Rating)
        && !numbers.is_empty())
    .then(|| {
        #[allow(clippy::cast_precision_loss)] // a form is not for 2^53 people
        let mean = numbers.iter().sum::<f64>() / numbers.len() as f64;
        js_round(mean * 100.0) / 100.0
    });
    QuestionSummary {
        id: question.id.clone(),
        label: question.label.clone(),
        kind: question.kind,
        answered: values.len(),
        choices: if counted { choices } else { Vec::new() },
        average,
        samples: if matches!(question.kind, QuestionType::Text | QuestionType::LongText) {
            values.iter().take(SAMPLES).map(|v| js_string(v)).collect()
        } else {
            Vec::new()
        },
    }
}

/// Totals for each question over these answers, the newest first.
///
/// ```
/// use domain_operations::forms::{QuestionType, blank_question, summarise};
/// use serde_json::json;
///
/// let q = blank_question("rate0001", QuestionType::Rating);
/// let totals = summarise(&[q], &[json!({"rate0001": 4}), json!({"rate0001": 5})]);
/// assert_eq!(totals[0].average, Some(4.5));
/// assert_eq!(totals[0].choices[3].count, 1);
/// ```
#[must_use]
pub fn summarise(questions: &[Question], responses: &[Value]) -> Vec<QuestionSummary> {
    questions
        .iter()
        .map(|question| summarise_one(question, responses))
        .collect()
}
