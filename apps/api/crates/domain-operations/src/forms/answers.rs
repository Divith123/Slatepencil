//! Judging, keeping and reading answers.

use domain_core::{calendar::is_day, text::is_js_space};
use serde_json::{Map, Value};

use super::model::{Question, QuestionType, limits, utf16_len};

/// What is wrong with an answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnswerProblem {
    /// The question it is about; `None` when it is about the answers as a whole.
    pub id: Option<String>,
    /// What to tell the person.
    pub message: String,
}

/// JavaScript's `String(number)`.
fn number_text(n: f64) -> String {
    if n == 0.0 {
        return "0".to_owned();
    }
    if !n.is_finite() {
        return if n.is_nan() {
            "NaN"
        } else if n > 0.0 {
            "Infinity"
        } else {
            "-Infinity"
        }
        .to_owned();
    }
    let magnitude = n.abs();
    if (1e-6..1e21).contains(&magnitude) {
        return format!("{n}");
    }
    let shown = format!("{n:e}");
    match shown.split_once('e') {
        Some((mantissa, exponent)) if !exponent.starts_with('-') => {
            format!("{mantissa}e+{exponent}")
        }
        _ => shown,
    }
}

/// JavaScript's `String(value)` for a value read from JSON.
///
/// ```
/// use domain_operations::forms::js_string;
/// use serde_json::json;
///
/// assert_eq!(js_string(&json!(3)), "3");
/// assert_eq!(js_string(&json!(2.5)), "2.5");
/// assert_eq!(js_string(&json!(true)), "true");
/// assert_eq!(js_string(&json!(["a", 1, null])), "a,1,");
/// assert_eq!(js_string(&json!({"a": 1})), "[object Object]");
/// ```
#[must_use]
pub fn js_string(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Number(n) => number_text(n.as_f64().unwrap_or(f64::NAN)),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".to_owned(),
        Value::Array(items) => items
            .iter()
            .map(|item| {
                if item.is_null() {
                    String::new()
                } else {
                    js_string(item)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_owned(),
    }
}

fn is_blank(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => true,
        Some(Value::String(text)) => text.trim_matches(is_js_space).is_empty(),
        Some(Value::Array(items)) => items.is_empty(),
        Some(_) => false,
    }
}

fn number_problem(question: &Question, value: &Value) -> Option<String> {
    let Some(n) = value.as_f64().filter(|n| n.is_finite()) else {
        return Some("Enter a number.".to_owned());
    };
    match (question.min, question.max) {
        (Some(min), Some(max)) if n < min || n > max => Some(format!(
            "Enter a number from {} to {}.",
            number_text(min),
            number_text(max)
        )),
        (Some(min), _) if n < min => {
            Some(format!("Enter a number of {} or more.", number_text(min)))
        }
        (_, Some(max)) if n > max => {
            Some(format!("Enter a number of {} or less.", number_text(max)))
        }
        _ => None,
    }
}

fn in_options(question: &Question, value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|text| question.options.iter().any(|option| option == text))
}

/// What is wrong with one answer; `None` when it is fit to keep. Blank answers are not checked here.
fn problem_with(question: &Question, value: &Value) -> Option<String> {
    match question.kind {
        QuestionType::Text | QuestionType::LongText => {
            let limit = if question.kind == QuestionType::Text {
                limits::SHORT_ANSWER
            } else {
                limits::LONG_ANSWER
            };
            let Some(text) = value.as_str() else {
                return Some("Write an answer.".to_owned());
            };
            (utf16_len(text.trim_matches(is_js_space)) > limit)
                .then(|| format!("Keep it under {limit} characters."))
        }
        QuestionType::Number => number_problem(question, value),
        QuestionType::Choice => {
            (!in_options(question, value)).then(|| "Choose one of the choices.".to_owned())
        }
        QuestionType::Multi => {
            let fine = value.as_array().is_some_and(|items| {
                items.iter().all(|one| in_options(question, one))
                    && items
                        .iter()
                        .enumerate()
                        .all(|(i, one)| !items.iter().take(i).any(|before| before == one))
            });
            (!fine).then(|| "Choose from the choices listed.".to_owned())
        }
        QuestionType::Date => {
            (!value.as_str().is_some_and(is_day)).then(|| "Choose a date.".to_owned())
        }
        QuestionType::YesNo => (!value.is_boolean()).then(|| "Answer yes or no.".to_owned()),
        QuestionType::Rating => {
            let fine = value
                .as_f64()
                .is_some_and(|n| n.fract() == 0.0 && (1.0..=5.0).contains(&n) && n.is_finite());
            (!fine).then(|| format!("Choose a rating from 1 to {}.", limits::RATING_MAX))
        }
    }
}

/// What is wrong with a set of answers to these questions, in words; empty when they may be kept.
/// An answer to a question the form does not ask is refused, so a form never collects more than it
/// said it would.
///
/// ```
/// use domain_operations::forms::{QuestionType, answer_problems, blank_question};
/// use serde_json::json;
///
/// let mut q = blank_question("size0001", QuestionType::Text);
/// q.required = true;
/// let problems = answer_problems(&[q], &json!({}));
/// assert_eq!(problems[0].message, "Answer this one.");
/// ```
#[must_use]
pub fn answer_problems(questions: &[Question], answers: &Value) -> Vec<AnswerProblem> {
    let Value::Object(given) = answers else {
        return vec![AnswerProblem {
            id: None,
            message: "Send the answers as a list.".to_owned(),
        }];
    };
    let mut problems = Vec::new();
    if given
        .keys()
        .any(|id| !questions.iter().any(|question| &question.id == id))
    {
        problems.push(AnswerProblem {
            id: None,
            message: "An answer came in for a question this form does not ask.".to_owned(),
        });
    }
    for question in questions {
        let value = given.get(&question.id);
        match value {
            _ if is_blank(value) => {
                if question.required {
                    problems.push(AnswerProblem {
                        id: Some(question.id.clone()),
                        message: "Answer this one.".to_owned(),
                    });
                }
            }
            Some(value) => {
                if let Some(message) = problem_with(question, value) {
                    problems.push(AnswerProblem {
                        id: Some(question.id.clone()),
                        message,
                    });
                }
            }
            None => {}
        }
    }
    problems
}

/// The answers as they are kept: only the questions asked, blanks left out, text trimmed.
///
/// ```
/// use domain_operations::forms::{QuestionType, blank_question, clean_answers};
/// use serde_json::json;
///
/// let q = blank_question("note0001", QuestionType::Text);
/// let kept = clean_answers(&[q], &json!({"note0001": "  hi ", "other": 1}));
/// assert_eq!(kept["note0001"], "hi");
/// assert_eq!(kept.len(), 1);
/// ```
#[must_use]
pub fn clean_answers(questions: &[Question], answers: &Value) -> Map<String, Value> {
    let mut kept = Map::new();
    for question in questions {
        let value = answers.get(&question.id);
        if is_blank(value) {
            continue;
        }
        if let Some(value) = value {
            kept.insert(
                question.id.clone(),
                match value {
                    Value::String(text) => Value::String(text.trim_matches(is_js_space).to_owned()),
                    other => other.clone(),
                },
            );
        }
    }
    kept
}

/// An answer in words, for a table cell or a spreadsheet column.
///
/// ```
/// use domain_operations::forms::{QuestionType, answer_text};
/// use serde_json::json;
///
/// assert_eq!(answer_text(QuestionType::YesNo, Some(&json!(true))), "Yes");
/// assert_eq!(answer_text(QuestionType::Multi, Some(&json!(["a", "b"]))), "a; b");
/// assert_eq!(answer_text(QuestionType::Text, None), "");
/// ```
#[must_use]
pub fn answer_text(kind: QuestionType, value: Option<&Value>) -> String {
    let Some(value) = value else {
        return String::new();
    };
    if kind == QuestionType::YesNo {
        return match value {
            Value::Bool(true) => "Yes",
            Value::Bool(false) => "No",
            _ => "",
        }
        .to_owned();
    }
    if let Value::Array(items) = value {
        return items
            .iter()
            .map(|item| {
                if item.is_null() {
                    String::new()
                } else {
                    js_string(item)
                }
            })
            .collect::<Vec<_>>()
            .join("; ");
    }
    js_string(value)
}
