//! Reading the questions a screen sends, and keeping them in their stored form.

use domain_core::text::{collapse_spaces, is_js_space};
use serde_json::Value;

use super::model::{Question, QuestionType, limits};

/// A question with the blanks a new one starts from.
///
/// ```
/// use domain_operations::forms::{QuestionType, blank_question};
///
/// let q = blank_question("abc", QuestionType::Choice);
/// assert_eq!(q.options, ["", ""]);
/// ```
#[must_use]
pub fn blank_question(id: &str, kind: QuestionType) -> Question {
    Question {
        id: id.to_owned(),
        kind,
        label: String::new(),
        why: String::new(),
        help: String::new(),
        required: false,
        sensitive: false,
        options: if kind.has_options() {
            vec![String::new(), String::new()]
        } else {
            Vec::new()
        },
        min: None,
        max: None,
    }
}

/// Options as they are kept: trimmed, spaces collapsed, and each once whatever its case.
///
/// ```
/// use domain_operations::forms::normalize_options;
///
/// let kept = normalize_options(&["  Red ".into(), "red".into(), "".into(), "Blue  sky".into()]);
/// assert_eq!(kept, ["Red", "Blue sky"]);
/// ```
#[must_use]
pub fn normalize_options(options: &[String]) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    let mut kept = Vec::new();
    for option in options {
        let clean = collapse_spaces(option);
        let key = clean.to_lowercase();
        if clean.is_empty() || !seen.insert(key) {
            continue;
        }
        kept.push(clean);
    }
    kept
}

/// A question as it is stored: trimmed, with only the parts its type uses.
///
/// ```
/// use domain_operations::forms::{QuestionType, blank_question, normalize_question};
///
/// let mut q = blank_question("abc", QuestionType::Text);
/// q.label = "  Size ".into();
/// q.min = Some(3.0);
/// let n = normalize_question(&q);
/// assert_eq!((n.label.as_str(), n.min), ("Size", None));
/// ```
#[must_use]
pub fn normalize_question(question: &Question) -> Question {
    let kind = question.kind;
    let is_number = kind == QuestionType::Number;
    Question {
        id: question.id.clone(),
        kind,
        label: question.label.trim_matches(is_js_space).to_owned(),
        why: question.why.trim_matches(is_js_space).to_owned(),
        help: question.help.trim_matches(is_js_space).to_owned(),
        required: question.required,
        sensitive: question.sensitive,
        options: if kind.has_options() {
            normalize_options(&question.options)
        } else {
            Vec::new()
        },
        min: if is_number { question.min } else { None },
        max: if is_number { question.max } else { None },
    }
}

fn text(value: Option<&Value>) -> String {
    value.and_then(Value::as_str).unwrap_or_default().to_owned()
}

fn number_or_none(value: Option<&Value>) -> Option<f64> {
    value.and_then(Value::as_f64).filter(|n| n.is_finite())
}

/// The questions as they arrive from a screen, made into questions. Anything that is not a
/// question is refused here; whether they are fit to keep is for [`super::form_problems`]. Only the
/// parts a type uses are kept, so a stray field never reaches the database.
///
/// ```
/// use domain_operations::forms::read_questions;
/// use serde_json::json;
///
/// let kept = read_questions(&[json!({"id": "abc", "type": "text", "label": " Name ", "extra": 1})]).unwrap();
/// assert_eq!(kept[0].label, "Name");
/// assert_eq!(read_questions(&[json!("text")]).unwrap_err(), "A question was not written as a question.");
/// ```
///
/// # Errors
///
/// The legacy sentence for too many questions, an entry that is not an object, or an unknown type.
pub fn read_questions(raw: &[Value]) -> Result<Vec<Question>, String> {
    if raw.len() > limits::QUESTIONS {
        return Err(format!("Ask at most {} questions.", limits::QUESTIONS));
    }
    raw.iter()
        .map(|entry| {
            let Value::Object(one) = entry else {
                return Err("A question was not written as a question.".to_owned());
            };
            let kind = one
                .get("type")
                .and_then(Value::as_str)
                .and_then(QuestionType::parse)
                .ok_or_else(|| "A question has an unknown type.".to_owned())?;
            let options = one
                .get("options")
                .and_then(Value::as_array)
                .map_or_default(|list| {
                    list.iter()
                        .filter_map(|item| item.as_str().map(str::to_owned))
                        .collect()
                });
            Ok(normalize_question(&Question {
                id: text(one.get("id")),
                kind,
                label: text(one.get("label")),
                why: text(one.get("why")),
                help: text(one.get("help")),
                required: one.get("required") == Some(&Value::Bool(true)),
                sensitive: one.get("sensitive") == Some(&Value::Bool(true)),
                options,
                min: number_or_none(one.get("min")),
                max: number_or_none(one.get("max")),
            }))
        })
        .collect()
}
