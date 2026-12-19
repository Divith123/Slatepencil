//! What a question or a blueprint must be before it is used, and which questions a rule picks.

use domain_core::text::{collapse_spaces, is_js_space};
use serde::{Deserialize, Serialize};

/// How hard a question is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "lowercase")]
pub enum Difficulty {
    /// Easy.
    Easy,
    /// Medium.
    Medium,
    /// Hard.
    Hard,
}

/// The difficulties, as a request spells them.
pub const DIFFICULTIES: [&str; 3] = ["easy", "medium", "hard"];

impl Difficulty {
    /// The word a request and the database use.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Easy => "easy",
            Self::Medium => "medium",
            Self::Hard => "hard",
        }
    }

    /// The difficulty a word names.
    ///
    /// ```
    /// use domain_academic::questions::Difficulty;
    ///
    /// assert_eq!(Difficulty::parse("hard"), Some(Difficulty::Hard));
    /// assert_eq!(Difficulty::parse("Hard"), None);
    /// ```
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "easy" => Some(Self::Easy),
            "medium" => Some(Self::Medium),
            "hard" => Some(Self::Hard),
            _ => None,
        }
    }
}

/// The limits a question and a blueprint are held to.
pub mod limits {
    /// Longest question text.
    pub const STEM: usize = 2000;
    /// Longest explanation.
    pub const EXPLANATION: usize = 2000;
    /// Longest choice.
    pub const OPTION: usize = 500;
    /// Fewest choices.
    pub const MIN_OPTIONS: usize = 2;
    /// Most choices.
    pub const MAX_OPTIONS: usize = 6;
    /// Most tags.
    pub const TAGS: usize = 8;
    /// Longest tag.
    pub const TAG: usize = 40;
    /// Most marks a question carries.
    pub const MAX_MARKS: i64 = 20;
    /// Longest review note.
    pub const NOTE: usize = 500;
    /// Longest name.
    pub const NAME: usize = 120;
    /// Most rules in a blueprint.
    pub const RULES: usize = 20;
    /// Most questions one rule draws.
    pub const PER_RULE: i64 = 100;
}

/// Trimmed, spacing collapsed, lower case: the form text is compared in.
fn normalize(text: &str) -> String {
    collapse_spaces(text).to_lowercase()
}

fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

/// Tags as they are kept: trimmed, lower case, once each, in the order they were given.
///
/// ```
/// use domain_academic::questions::normalize_tags;
///
/// assert_eq!(normalize_tags(&["  Algebra ", "algebra", "", "Fractions  1"]), ["algebra", "fractions 1"]);
/// ```
#[must_use]
pub fn normalize_tags<S: AsRef<str>>(tags: &[S]) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for tag in tags {
        let clean = normalize(tag.as_ref());
        if !clean.is_empty() && !kept.contains(&clean) {
            kept.push(clean);
        }
    }
    kept
}

/// One choice of a question as the rules read it.
#[derive(Debug, Clone, Copy)]
pub struct OptionFields<'a> {
    /// What it says.
    pub text: &'a str,
    /// Whether it is the right one.
    pub correct: bool,
}

/// A question as the rules read it.
#[derive(Debug, Clone, Copy)]
pub struct QuestionFields<'a> {
    /// The question.
    pub stem: &'a str,
    /// The explanation.
    pub explanation: &'a str,
    /// The tags as written.
    pub tags: &'a [String],
    /// The marks it carries.
    pub marks: i64,
    /// The choices.
    pub options: &'a [OptionFields<'a>],
}

/// What is wrong with a question, in words; empty when it may be sent for review.
///
/// ```
/// use domain_academic::questions::{OptionFields, QuestionFields, question_problems};
///
/// let options = [OptionFields { text: "4", correct: true }, OptionFields { text: "5", correct: false }];
/// let fields = QuestionFields { stem: "2 + 2", explanation: "", tags: &[], marks: 1, options: &options };
/// assert!(question_problems(&fields).is_empty());
/// let bare = QuestionFields { stem: " ", options: &[], ..fields };
/// assert_eq!(question_problems(&bare).len(), 3);
/// ```
#[must_use]
pub fn question_problems(fields: &QuestionFields<'_>) -> Vec<String> {
    let mut problems = Vec::new();
    if fields.stem.trim_matches(is_js_space).is_empty() {
        problems.push("Write the question.".to_owned());
    }
    if units(fields.stem) > limits::STEM {
        problems.push(format!(
            "Keep the question under {} characters.",
            limits::STEM
        ));
    }
    if units(fields.explanation) > limits::EXPLANATION {
        problems.push(format!(
            "Keep the explanation under {} characters.",
            limits::EXPLANATION
        ));
    }
    if fields.marks < 1 || fields.marks > limits::MAX_MARKS {
        problems.push(format!(
            "Marks are a whole number from 1 to {}.",
            limits::MAX_MARKS
        ));
    }
    if normalize_tags(fields.tags).len() > limits::TAGS {
        problems.push(format!("Use at most {} tags.", limits::TAGS));
    }
    if fields
        .tags
        .iter()
        .any(|tag| units(tag.trim_matches(is_js_space)) > limits::TAG)
    {
        problems.push(format!("Keep a tag under {} characters.", limits::TAG));
    }
    option_problems(fields.options, &mut problems);
    problems
}

fn option_problems(options: &[OptionFields<'_>], problems: &mut Vec<String>) {
    if options.len() < limits::MIN_OPTIONS || options.len() > limits::MAX_OPTIONS {
        problems.push(format!(
            "Give between {} and {} choices.",
            limits::MIN_OPTIONS,
            limits::MAX_OPTIONS
        ));
    }
    if options
        .iter()
        .any(|option| option.text.trim_matches(is_js_space).is_empty())
    {
        problems.push("Fill in every choice.".to_owned());
    }
    if options
        .iter()
        .any(|option| units(option.text) > limits::OPTION)
    {
        problems.push(format!(
            "Keep a choice under {} characters.",
            limits::OPTION
        ));
    }
    let texts: Vec<String> = options
        .iter()
        .map(|option| normalize(option.text))
        .filter(|text| !text.is_empty())
        .collect();
    let mut seen: Vec<&String> = Vec::new();
    let repeats = texts.iter().any(|text| {
        let again = seen.contains(&text);
        seen.push(text);
        again
    });
    if repeats {
        problems.push("Two choices say the same thing.".to_owned());
    }
    if options.iter().filter(|option| option.correct).count() != 1 {
        problems.push("Mark exactly one choice as correct.".to_owned());
    }
}

/// Draw `count` approved questions that carry `tag` and have `difficulty`; a rule left open matches any.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct BlueprintRule {
    /// The tag a question must carry.
    pub tag: Option<String>,
    /// The difficulty a question must have.
    pub difficulty: Option<Difficulty>,
    /// How many to draw.
    pub count: i64,
}

/// What is wrong with a blueprint's rules, in words; empty when a paper can be drawn from them.
///
/// ```
/// use domain_academic::questions::blueprint_problems;
///
/// assert_eq!(blueprint_problems(&[]), ["Add at least one rule."]);
/// ```
#[must_use]
pub fn blueprint_problems(rules: &[BlueprintRule]) -> Vec<String> {
    let mut problems = Vec::new();
    if rules.is_empty() {
        problems.push("Add at least one rule.".to_owned());
    }
    if rules.len() > limits::RULES {
        problems.push(format!("Use at most {} rules.", limits::RULES));
    }
    if rules
        .iter()
        .any(|rule| rule.count < 1 || rule.count > limits::PER_RULE)
    {
        problems.push(format!(
            "Each rule draws from 1 to {} questions.",
            limits::PER_RULE
        ));
    }
    problems
}

/// Whether an approved question meets a rule: the tag, if the rule names one, and the difficulty.
///
/// ```
/// use domain_academic::questions::{BlueprintRule, Difficulty, meets_rule};
///
/// let rule = BlueprintRule { tag: Some(" Algebra ".into()), difficulty: None, count: 1 };
/// assert!(meets_rule(&["algebra".to_owned()], Difficulty::Hard, &rule));
/// assert!(!meets_rule(&["geometry".to_owned()], Difficulty::Hard, &rule));
/// ```
#[must_use]
pub fn meets_rule(tags: &[String], difficulty: Difficulty, rule: &BlueprintRule) -> bool {
    if rule.difficulty.is_some_and(|wanted| wanted != difficulty) {
        return false;
    }
    rule.tag
        .as_deref()
        .is_none_or(|tag| tags.contains(&normalize(tag)))
}
