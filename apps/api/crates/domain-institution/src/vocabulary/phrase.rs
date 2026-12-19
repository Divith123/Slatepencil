//! Saying a template in an institution's words.

use std::sync::LazyLock;

use regex::Regex;

use super::{
    Terms,
    data::{LABEL_KEYS, NOUN_KEYS},
};

/// A template named something that is not a concept.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("Not a concept: {0}")]
pub struct VocabularyError(pub String);

static PLACEHOLDER: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(\{\{|\}\})|\{([^{}]+)\}").ok());
static CONCEPT: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^(?:(an?|An?) )?([A-Za-z]+)(\.many)?$").ok());

/// `a` or `an` by how the word sounds: "an academic advisor", "a university", "a one-day course".
///
/// ```
/// use domain_institution::vocabulary::article_for;
///
/// assert_eq!(article_for("academic"), "an");
/// assert_eq!(article_for("university"), "a");
/// assert_eq!(article_for("One-day"), "a");
/// ```
#[must_use]
pub fn article_for(word: &str) -> &'static str {
    let head: String = word
        .chars()
        .take(3)
        .collect::<String>()
        .to_ascii_lowercase();
    let vowel = head.chars().next().is_some_and(|c| "aeiou".contains(c));
    let exception = ["uni", "use", "one", "onc"]
        .iter()
        .any(|p| head.starts_with(p))
        || head.starts_with("eu");
    if vowel && !exception { "an" } else { "a" }
}

/// A word for the middle of a sentence: "Class teacher" → "class teacher"; "Student ID" keeps "ID".
///
/// ```
/// use domain_institution::vocabulary::lower;
///
/// assert_eq!(lower("Class teacher"), "class teacher");
/// assert_eq!(lower("Student ID"), "student ID");
/// ```
#[must_use]
pub fn lower(word: &str) -> String {
    word.split(' ')
        .map(|part| {
            let shouting = part.chars().count() >= 2
                && part
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '.');
            if shouting {
                part.to_owned()
            } else {
                part.to_lowercase()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn word_of(key: &str, many: bool, terms: &Terms, whole: &str) -> Result<String, VocabularyError> {
    if let Some(at) = NOUN_KEYS.iter().position(|k| *k == key) {
        let noun = terms
            .noun(at)
            .ok_or_else(|| VocabularyError(whole.to_owned()))?;
        return Ok(if many { noun.1.clone() } else { noun.0.clone() });
    }
    if !many && let Some(at) = LABEL_KEYS.iter().position(|k| *k == key) {
        return terms
            .label(at)
            .map(str::to_owned)
            .ok_or_else(|| VocabularyError(whole.to_owned()));
    }
    Err(VocabularyError(whole.to_owned()))
}

fn render(body: &str, terms: &Terms, whole: &str) -> Result<String, VocabularyError> {
    let caps = CONCEPT
        .as_ref()
        .and_then(|re| re.captures(body))
        .ok_or_else(|| VocabularyError(whole.to_owned()))?;
    let article = caps.get(1).map(|m| m.as_str());
    let raw = caps.get(2).map_or("", |m| m.as_str());
    let many = caps.get(3).is_some();
    let capital = raw.chars().next().is_some_and(|c| c.is_ascii_uppercase());
    let mut key = raw.to_owned();
    if let Some(first) = key.get_mut(..1) {
        first.make_ascii_lowercase();
    }
    let word = word_of(&key, many, terms, whole)?;
    let shaped = if capital && article.is_none() {
        word
    } else {
        lower(&word)
    };
    let Some(article) = article else {
        return Ok(shaped);
    };
    let said = format!("{} {shaped}", article_for(&shaped));
    if article.starts_with('A') {
        let mut chars = said.chars();
        Ok(chars
            .next()
            .map_or_default(|c| c.to_uppercase().chain(chars).collect()))
    } else {
        Ok(said)
    }
}

/// Says a template in the institution's words:
///
/// - `"That {person} was not found."` → "That learner was not found."
/// - `"Add {a section} to each {group}."` → "Add a batch to each course."
/// - `"{Person.many} owing"` → "Students owing"
/// - `"No {person} has the {idNumber} 12."` → "No student has the admission no. 12."
///
/// A capital first letter capitalises the word; `.many` takes the plural; `a ` or `A ` in front
/// (`an ` too) adds the right article, whichever was written. `{{` and `}}` are a literal brace.
///
/// # Errors
///
/// Any other name in braces is a mistake.
///
/// ```
/// use domain_institution::vocabulary::{Terms, phrase};
///
/// let terms = Terms::default();
/// assert_eq!(phrase("That {person} was not found.", &terms).unwrap(), "That student was not found.");
/// assert_eq!(phrase("{{kept}} and {a section}", &terms).unwrap(), "{kept} and a section");
/// assert!(phrase("{nonsense}", &terms).is_err());
/// ```
pub fn phrase(text: &str, terms: &Terms) -> Result<String, VocabularyError> {
    let Some(placeholder) = PLACEHOLDER.as_ref() else {
        return Ok(text.to_owned());
    };
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for caps in placeholder.captures_iter(text) {
        let Some(whole) = caps.get(0) else { continue };
        out.push_str(text.get(last..whole.start()).unwrap_or_default());
        if let Some(escaped) = caps.get(1) {
            out.push_str(escaped.as_str().get(..1).unwrap_or_default());
        } else {
            let body = caps.get(2).map_or("", |m| m.as_str());
            out.push_str(&render(body, terms, whole.as_str())?);
        }
        last = whole.end();
    }
    out.push_str(text.get(last..).unwrap_or_default());
    Ok(out)
}

/// A template said in these words; one that cannot be said is returned as written (and logged),
/// as the legacy `VocabularyService.say` does.
#[must_use]
pub fn say(text: &str, terms: &Terms) -> String {
    phrase(text, terms).unwrap_or_else(|_| text.to_owned())
}
