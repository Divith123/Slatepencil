//! What stands between a form and being saved, and between a draft and its recipients.

use std::collections::HashSet;

use domain_core::text::is_js_space;

use super::{
    model::{FormInput, FormKind, QuestionType, limits, utf16_len},
    questions::normalize_options,
};

fn too_long(what: &str, limit: usize) -> String {
    format!("Keep {what} under {limit} characters.")
}

fn is_day_shape(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| {
            if matches!(i, 4 | 7) {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        })
}

fn is_question_id(text: &str) -> bool {
    (3..=16).contains(&text.len())
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

fn trimmed_len(text: &str) -> usize {
    utf16_len(text.trim_matches(is_js_space))
}

fn settings_problems(input: &FormInput, problems: &mut Vec<String>) {
    if trimmed_len(&input.name) == 0 {
        problems.push("Give the form a name.".to_owned());
    }
    if trimmed_len(&input.name) > limits::NAME {
        problems.push(too_long("the name", limits::NAME));
    }
    if utf16_len(&input.description) > limits::DESCRIPTION {
        problems.push(too_long("the description", limits::DESCRIPTION));
    }
    if utf16_len(&input.purpose) > limits::PURPOSE {
        problems.push(too_long("what it is for", limits::PURPOSE));
    }
    if utf16_len(&input.consent_text) > limits::CONSENT_TEXT {
        problems.push(too_long("the consent text", limits::CONSENT_TEXT));
    }
    if !(1..=limits::RETENTION_MAX).contains(&input.retention_days) {
        problems.push(format!(
            "Keep answers for between 1 and {} days.",
            limits::RETENTION_MAX
        ));
    }
    if input.closes_on.as_deref().is_some_and(|d| !is_day_shape(d)) {
        problems.push("Choose the last day it takes answers, or leave it empty.".to_owned());
    }
    if !input.all_classes && input.class_ids.is_empty() {
        problems.push("Choose who it is for, or send it to everyone.".to_owned());
    }
    if input.class_ids.len() > limits::CLASSES {
        problems.push(format!("Choose at most {} groups.", limits::CLASSES));
    }
    if input.reviewer_ids.len() > limits::REVIEWERS {
        problems.push(format!(
            "Name at most {} people who read the answers.",
            limits::REVIEWERS
        ));
    }
    if input.anonymous && input.kind == FormKind::Consent {
        problems
            .push("A consent form has to say who agreed, so it cannot be anonymous.".to_owned());
    }
}

fn question_problems(input: &FormInput, problems: &mut Vec<String>) {
    if input.questions.len() > limits::QUESTIONS {
        problems.push(format!("Ask at most {} questions.", limits::QUESTIONS));
    }
    let mut seen = HashSet::new();
    for (index, question) in input.questions.iter().enumerate() {
        let at = format!("Question {}", index + 1);
        if !is_question_id(&question.id) || seen.contains(question.id.as_str()) {
            problems.push(format!("{at} has no valid identity."));
        }
        seen.insert(question.id.as_str());
        if utf16_len(&question.label) > limits::LABEL {
            problems.push(format!("{at}: {}", too_long("the question", limits::LABEL)));
        }
        if utf16_len(&question.why) > limits::WHY {
            problems.push(format!("{at}: {}", too_long("the reason", limits::WHY)));
        }
        if utf16_len(&question.help) > limits::HELP {
            problems.push(format!("{at}: {}", too_long("the hint", limits::HELP)));
        }
        if question.kind.has_options() {
            if question.options.len() > limits::OPTIONS {
                problems.push(format!("{at}: offer at most {} choices.", limits::OPTIONS));
            }
            if question
                .options
                .iter()
                .any(|option| utf16_len(option) > limits::OPTION)
            {
                problems.push(format!("{at}: {}", too_long("a choice", limits::OPTION)));
            }
        }
        if question.kind == QuestionType::Number
            && let (Some(min), Some(max)) = (question.min, question.max)
            && min > max
        {
            problems.push(format!("{at}: the lowest number is above the highest."));
        }
    }
}

/// What is wrong with a form's settings and questions, in words; empty when it may be saved as a
/// draft.
///
/// # Differs from the legacy
///
/// The legacy also said "Choose what kind of form this is." and "Question N has an unknown type."
/// for a kind or type that is not one. Here a kind and a type are enums, and the request is refused
/// before a form is built (`read_questions`, the body's `IsIn`), as it was in the legacy.
///
/// ```
/// use domain_operations::forms::{FormInput, FormKind, form_problems};
///
/// let blank = FormInput {
///     name: "  ".into(),
///     description: String::new(),
///     kind: FormKind::Form,
///     purpose: String::new(),
///     anonymous: false,
///     allow_change: true,
///     consent_text: String::new(),
///     retention_days: 365,
///     closes_on: None,
///     all_classes: true,
///     class_ids: vec![],
///     reviewer_ids: vec![],
///     questions: vec![],
/// };
/// assert_eq!(form_problems(&blank), ["Give the form a name."]);
/// ```
#[must_use]
pub fn form_problems(input: &FormInput) -> Vec<String> {
    let mut problems = Vec::new();
    settings_problems(input, &mut problems);
    question_problems(input, &mut problems);
    problems
}

/// What stands between a form and its recipients: everything [`form_problems`] allows in a draft
/// but a form cannot go out with. A form that collects must say what for and why each question is
/// asked, and anything sensitive needs the respondent's consent.
///
/// ```
/// use domain_operations::forms::{FormInput, FormKind, publish_problems};
///
/// let draft = FormInput {
///     name: "Trip".into(),
///     description: String::new(),
///     kind: FormKind::Form,
///     purpose: String::new(),
///     anonymous: false,
///     allow_change: true,
///     consent_text: String::new(),
///     retention_days: 365,
///     closes_on: None,
///     all_classes: true,
///     class_ids: vec![],
///     reviewer_ids: vec![],
///     questions: vec![],
/// };
/// assert_eq!(
///     publish_problems(&draft),
///     ["Say what the answers are collected for.", "Ask at least one question."]
/// );
/// ```
#[must_use]
pub fn publish_problems(input: &FormInput) -> Vec<String> {
    let mut problems = form_problems(input);
    if !problems.is_empty() {
        return problems;
    }
    let consent_length = trimmed_len(&input.consent_text);
    if trimmed_len(&input.purpose) < limits::PURPOSE_MIN {
        problems.push("Say what the answers are collected for.".to_owned());
    }
    if input.kind == FormKind::Consent {
        if consent_length < limits::PURPOSE_MIN {
            problems.push("Write what the respondent is agreeing to.".to_owned());
        }
    } else if input.questions.is_empty() {
        problems.push("Ask at least one question.".to_owned());
    }
    if input.kind == FormKind::Poll && input.questions.len() != 1 {
        problems.push("A poll asks exactly one question.".to_owned());
    }
    if input.kind == FormKind::Poll && consent_length > 0 {
        problems
            .push("A poll takes no consent text. Use a consent form to ask permission.".to_owned());
    }
    for (index, question) in input.questions.iter().enumerate() {
        let at = format!("Question {}", index + 1);
        if trimmed_len(&question.label) == 0 {
            problems.push(format!("{at} needs the question itself."));
        }
        if trimmed_len(&question.why) < limits::WHY_MIN {
            problems.push(format!("{at} needs the reason it is asked."));
        }
        if question.kind.has_options() && normalize_options(&question.options).len() < 2 {
            problems.push(format!("{at} needs at least two choices."));
        }
        if question.sensitive && consent_length < limits::PURPOSE_MIN {
            problems.push(format!(
                "{at} is sensitive, so the form needs consent text."
            ));
        }
    }
    if input.kind == FormKind::Poll && input.questions.first().is_some_and(|q| !q.required) {
        problems.push("The question of a poll has to be required.".to_owned());
    }
    problems
}

/// Whether a form takes the respondent's consent: it is a consent form, or it has a consent text.
///
/// ```
/// use domain_operations::forms::{FormKind, asks_consent};
///
/// assert!(asks_consent(FormKind::Consent, ""));
/// assert!(asks_consent(FormKind::Form, " We keep this. "));
/// assert!(!asks_consent(FormKind::Survey, "   "));
/// ```
#[must_use]
pub fn asks_consent(kind: FormKind, consent_text: &str) -> bool {
    kind == FormKind::Consent || !consent_text.trim_matches(is_js_space).is_empty()
}
