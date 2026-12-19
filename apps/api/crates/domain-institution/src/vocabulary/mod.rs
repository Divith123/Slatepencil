//! What an institution calls things.
//!
//! Product copy is written once, with concepts in braces (`"That {person} was not found."`), and
//! said in each institution's words. What those words are depends on what the institution said it
//! is at onboarding: its type, its kind, its country, how it divides the year. The words come from
//! a table generated from the legacy (`parity/gen/vocabulary-data.ts`); the rules that choose among
//! them and the saying of a template are held to the legacy by `tests/parity_vocabulary.rs`.
//!
//! Only the nouns and the labels are here. The legacy vocabulary also carries sample texts, module
//! names and the stages of schooling; none of them takes part in saying a sentence, and the Rust
//! API serves none of them.

mod data;
mod phrase;

use serde_json::Value;

use self::data::{BASE_LABELS, BASE_NOUNS, RULES};
use crate::workspace::{is_institution_type, kind_or};

pub use phrase::{VocabularyError, article_for, lower, phrase, say};

/// A rule: when it applies, and the nouns and labels it changes.
pub(crate) struct Rule {
    types: Option<&'static [&'static str]>,
    kinds: Option<&'static [&'static str]>,
    countries: Option<&'static [&'static str]>,
    term_systems: Option<&'static [&'static str]>,
    levels: Option<&'static [&'static str]>,
    nouns: &'static [(usize, &'static str, &'static str)],
    labels: &'static [(usize, &'static str)],
}

/// What the words depend on, read from an institution's answers.
struct Profile {
    institution_type: String,
    kind: String,
    country: String,
    term_system: String,
    levels: Vec<String>,
}

impl Rule {
    /// How much a rule counts when two rules set the same word: the more it says about the
    /// institution, the more it wins.
    fn specificity(&self) -> u32 {
        [
            (self.types.is_some(), 1),
            (self.countries.is_some(), 2),
            (self.kinds.is_some(), 4),
            (self.levels.is_some(), 4),
            (self.term_systems.is_some(), 8),
        ]
        .into_iter()
        .filter(|(present, _)| *present)
        .map(|(_, weight)| weight)
        .sum()
    }

    fn matches(&self, profile: &Profile) -> bool {
        let one_of = |wanted: Option<&[&str]>, have: &str| wanted.is_none_or(|w| w.contains(&have));
        one_of(self.types, &profile.institution_type)
            && one_of(self.kinds, &profile.kind)
            && one_of(self.countries, &profile.country)
            && one_of(self.term_systems, &profile.term_system)
            && self.levels.is_none_or(|wanted| {
                wanted
                    .iter()
                    .any(|level| profile.levels.iter().any(|have| have == level))
            })
    }
}

/// The words of one institution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Terms {
    /// Singular and plural of each noun, in the order templates may name them.
    nouns: Vec<(String, String)>,
    /// Each label.
    labels: Vec<String>,
}

impl Terms {
    fn base() -> Self {
        Self {
            nouns: BASE_NOUNS
                .iter()
                .map(|(one, many)| ((*one).to_owned(), (*many).to_owned()))
                .collect(),
            labels: BASE_LABELS
                .iter()
                .map(|label| (*label).to_owned())
                .collect(),
        }
    }

    /// The singular and plural of the noun at `at`.
    pub(crate) fn noun(&self, at: usize) -> Option<&(String, String)> {
        self.nouns.get(at)
    }

    /// The label at `at`.
    pub(crate) fn label(&self, at: usize) -> Option<&str> {
        self.labels.get(at).map(String::as_str)
    }
}

impl Default for Terms {
    /// What a school is called when nothing else is known: international English.
    fn default() -> Self {
        terms_for(None, None, None, None, &[])
    }
}

/// The words of an institution from what it answered at onboarding. Anything not answered falls
/// back to a school, the commonest institution, in international English.
///
/// ```
/// use domain_institution::vocabulary::{phrase, terms_for};
///
/// let college = terms_for(Some("college"), Some("degree-college"), Some("IN"), None, &[]);
/// assert_eq!(phrase("{Person.many} owing", &college).unwrap(), "Students owing");
/// let us_school = terms_for(Some("school"), None, Some("us"), None, &[]);
/// assert_eq!(phrase("{IdNumber}", &us_school).unwrap(), "Student ID");
/// ```
#[must_use]
pub fn terms_for(
    institution_type: Option<&str>,
    kind: Option<&str>,
    country_code: Option<&str>,
    term_system: Option<&str>,
    levels: &[String],
) -> Terms {
    let institution_type = institution_type
        .filter(|t| is_institution_type(t))
        .unwrap_or("school")
        .to_owned();
    let profile = Profile {
        kind: kind_or(&institution_type, kind),
        institution_type,
        country: country_code
            .unwrap_or_default()
            .trim_matches(domain_core::text::is_js_space)
            .to_uppercase(),
        term_system: term_system.unwrap_or_default().to_owned(),
        levels: levels.to_vec(),
    };
    let mut applying: Vec<(u32, usize, &Rule)> = RULES
        .iter()
        .enumerate()
        .filter(|(_, rule)| rule.matches(&profile))
        .map(|(index, rule)| (rule.specificity(), index, rule))
        .collect();
    applying.sort_by_key(|(weight, index, _)| (*weight, *index));
    let mut terms = Terms::base();
    for (_, _, rule) in applying {
        for (at, one, many) in rule.nouns {
            if let Some(slot) = terms.nouns.get_mut(*at) {
                *slot = ((*one).to_owned(), (*many).to_owned());
            }
        }
        for (at, label) in rule.labels {
            if let Some(slot) = terms.labels.get_mut(*at) {
                (*label).clone_into(slot);
            }
        }
    }
    terms
}

/// The words of a saved institution row: its type, its kind, its country and the registration
/// answers (how the year is divided, the levels taught).
///
/// ```
/// use domain_institution::vocabulary::{phrase, terms_of_workspace};
/// use serde_json::json;
///
/// let terms = terms_of_workspace("university", "university", "GB", &json!({"termSystem": "term"}));
/// assert_eq!(phrase("{Term.many}", &terms).unwrap(), "Terms");
/// ```
#[must_use]
pub fn terms_of_workspace(
    institution_type: &str,
    institution_kind: &str,
    country_code: &str,
    registration: &Value,
) -> Terms {
    let term_system = registration
        .get("termSystem")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let levels: Vec<String> = registration
        .get("levels")
        .and_then(Value::as_array)
        .map_or_default(|list| {
            list.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        });
    terms_for(
        Some(institution_type),
        Some(institution_kind),
        Some(country_code),
        Some(term_system),
        &levels,
    )
}
