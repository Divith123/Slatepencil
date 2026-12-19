//! What a form and its questions are made of.

use serde::{Deserialize, Serialize};

/// The limits a form keeps to.
pub mod limits {
    /// The longest name.
    pub const NAME: usize = 120;
    /// The longest description.
    pub const DESCRIPTION: usize = 1000;
    /// The longest statement of what a form is for.
    pub const PURPOSE: usize = 300;
    /// The longest consent text.
    pub const CONSENT_TEXT: usize = 2000;
    /// The most questions.
    pub const QUESTIONS: usize = 30;
    /// The longest question.
    pub const LABEL: usize = 200;
    /// The longest reason for a question.
    pub const WHY: usize = 200;
    /// The longest hint.
    pub const HELP: usize = 300;
    /// The most choices to a question.
    pub const OPTIONS: usize = 20;
    /// The longest choice.
    pub const OPTION: usize = 100;
    /// The longest short answer.
    pub const SHORT_ANSWER: usize = 300;
    /// The longest long answer.
    pub const LONG_ANSWER: usize = 2000;
    /// The most days answers are kept.
    pub const RETENTION_MAX: i64 = 3650;
    /// Days answers are kept unless the form says otherwise.
    pub const RETENTION_DEFAULT: i64 = 365;
    /// The most reviewers.
    pub const REVIEWERS: usize = 20;
    /// The most groups.
    pub const CLASSES: usize = 100;
    /// The least characters that can say what a form is for, or what a consent covers.
    pub const PURPOSE_MIN: usize = 10;
    /// The least characters that can say why a question is asked.
    pub const WHY_MIN: usize = 3;
    /// The top of a rating.
    pub const RATING_MAX: i64 = 5;
}

/// The length JavaScript gives text: UTF-16 code units.
///
/// ```
/// use domain_operations::forms::utf16_len;
///
/// assert_eq!(utf16_len("ab"), 2);
/// assert_eq!(utf16_len("😀"), 2);
/// ```
#[must_use]
pub fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// A number as `JSON.stringify` writes it: a whole number without a decimal point.
///
/// ```
/// use domain_operations::forms::{QuestionType, blank_question};
///
/// let mut q = blank_question("abc", QuestionType::Number);
/// q.min = Some(5.0);
/// q.max = Some(2.5);
/// let json = serde_json::to_string(&q).unwrap();
/// assert!(json.contains(r#""min":5,"max":2.5"#), "{json}");
/// ```
///
/// # Errors
///
/// The serializer's error.
#[allow(clippy::cast_possible_truncation)] // checked to be whole and within 2^53 just above
pub fn whole_if_whole<S: serde::Serializer>(
    number: &Option<f64>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match number {
        Some(n) if n.fract() == 0.0 && n.abs() < 9_007_199_254_740_992.0 => {
            serializer.serialize_i64(*n as i64)
        }
        Some(n) => serializer.serialize_f64(*n),
        None => serializer.serialize_none(),
    }
}

/// What a form is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FormKind {
    /// Collects details.
    #[serde(rename = "form")]
    Form,
    /// Asks what people think.
    #[serde(rename = "survey")]
    Survey,
    /// One question.
    #[serde(rename = "poll")]
    Poll,
    /// Asks permission.
    #[serde(rename = "consent")]
    Consent,
}

impl FormKind {
    /// The word the database and the API use.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Form => "form",
            Self::Survey => "survey",
            Self::Poll => "poll",
            Self::Consent => "consent",
        }
    }

    /// The kind a word names.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        Some(match word {
            "form" => Self::Form,
            "survey" => Self::Survey,
            "poll" => Self::Poll,
            "consent" => Self::Consent,
            _ => return None,
        })
    }
}

/// What a question takes as an answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuestionType {
    /// A short answer.
    #[serde(rename = "text")]
    Text,
    /// A long answer.
    #[serde(rename = "longText")]
    LongText,
    /// A number.
    #[serde(rename = "number")]
    Number,
    /// One of the choices.
    #[serde(rename = "choice")]
    Choice,
    /// Several of the choices.
    #[serde(rename = "multi")]
    Multi,
    /// A day.
    #[serde(rename = "date")]
    Date,
    /// Yes or no.
    #[serde(rename = "yesNo")]
    YesNo,
    /// A rating from 1 to 5.
    #[serde(rename = "rating")]
    Rating,
}

impl QuestionType {
    /// The word the database and the API use.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::LongText => "longText",
            Self::Number => "number",
            Self::Choice => "choice",
            Self::Multi => "multi",
            Self::Date => "date",
            Self::YesNo => "yesNo",
            Self::Rating => "rating",
        }
    }

    /// The type a word names.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        Some(match word {
            "text" => Self::Text,
            "longText" => Self::LongText,
            "number" => Self::Number,
            "choice" => Self::Choice,
            "multi" => Self::Multi,
            "date" => Self::Date,
            "yesNo" => Self::YesNo,
            "rating" => Self::Rating,
            _ => return None,
        })
    }

    /// Whether the question offers choices.
    #[must_use]
    pub const fn has_options(self) -> bool {
        matches!(self, Self::Choice | Self::Multi)
    }
}

/// One question on a form.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Question {
    /// Stays the same across versions, so answers to it can be followed.
    pub id: String,
    /// What it takes.
    #[serde(rename = "type")]
    pub kind: QuestionType,
    /// The question itself.
    pub label: String,
    /// Why it is asked; shown to whoever answers.
    pub why: String,
    /// A hint.
    pub help: String,
    /// Whether it must be answered.
    pub required: bool,
    /// Health, belief, or anything else that needs the respondent's explicit consent to collect.
    pub sensitive: bool,
    /// For `choice` and `multi`.
    pub options: Vec<String>,
    /// For `number`.
    #[serde(serialize_with = "whole_if_whole")]
    pub min: Option<f64>,
    /// For `number`.
    #[serde(serialize_with = "whole_if_whole")]
    pub max: Option<f64>,
}

/// A form as it is written. The rules that make it fit to save are [`super::form_problems`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormInput {
    /// What it is called.
    pub name: String,
    /// What it is about.
    pub description: String,
    /// What kind of form it is.
    pub kind: FormKind,
    /// What the form collects its answers for.
    pub purpose: String,
    /// Whether answers keep no link back to who gave them.
    pub anonymous: bool,
    /// Whether a respondent may change their answers while it is open.
    pub allow_change: bool,
    /// What a respondent agrees to; required for consent forms and for sensitive questions.
    pub consent_text: String,
    /// Days answers are kept after they were last given.
    pub retention_days: i64,
    /// The last day it takes answers; `None` for no end.
    pub closes_on: Option<String>,
    /// Whether it is for everyone.
    pub all_classes: bool,
    /// The groups it is for, when not everyone.
    pub class_ids: Vec<String>,
    /// Who reads the answers besides its author.
    pub reviewer_ids: Vec<String>,
    /// What it asks.
    pub questions: Vec<Question>,
}
