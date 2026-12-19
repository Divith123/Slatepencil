//! The marks a save carries, and how they compare with the marks that already stand.

use std::{
    collections::{HashMap, HashSet},
    hash::BuildHasher,
};

use domain_core::text::{clean_text, cut_utf16};
use serde_json::Value;

use super::{parse_status, status_label};

const NOTE_MAX: usize = 200;
const REASON_MAX: usize = 200;
const BATCH_ID_MAX: usize = 64;

/// One mark as it travels: a status, or `None` to take the mark back, with its note.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    /// The mark.
    pub status: Option<&'static str>,
    /// The note, cleaned.
    pub note: String,
}

/// What a student already had.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prior {
    /// The mark that stands.
    pub status: Option<String>,
    /// Its note.
    pub note: String,
}

/// One change to a mark, as the diff of a save reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkChange {
    /// The student.
    pub student_id: String,
    /// What the mark was.
    pub prior_status: Option<String>,
    /// Its note.
    pub prior_note: String,
    /// What it became.
    pub new_status: Option<&'static str>,
    /// Its note.
    pub new_note: String,
}

/// The marks a save carries, checked the same way for a day's register and a lesson's: at least
/// one, at most `max`, each student named once, each status a real one, each note kept within its
/// bound. A status of `null` takes the mark back. The students come back in the order named.
///
/// # Errors
///
/// The sentence for what is wrong.
///
/// ```
/// use domain_academic::attendance::parse_marks;
/// use serde_json::json;
///
/// let marks = parse_marks(Some(&json!([{"studentId": "a", "status": "late", "note": " ok "}])), 500).unwrap();
/// assert_eq!(marks[0].1.note, "ok");
/// assert_eq!(parse_marks(None, 500), Err("There are no marks to save.".to_owned()));
/// ```
pub fn parse_marks(raw: Option<&Value>, max: usize) -> Result<Vec<(String, Mark)>, String> {
    let Some(items) = raw.and_then(Value::as_array).filter(|a| !a.is_empty()) else {
        return Err("There are no marks to save.".to_owned());
    };
    if items.len() > max {
        return Err(format!("A register holds at most {max} {{person.many}}."));
    }
    let mut seen = HashSet::new();
    let mut entries = Vec::with_capacity(items.len());
    for item in items {
        let student_id = item
            .get("studentId")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if student_id.is_empty() || !seen.insert(student_id) {
            return Err("Each {person} can be marked once.".to_owned());
        }
        let status = match item.get("status") {
            Some(Value::Null) => None,
            other => Some(
                other
                    .and_then(Value::as_str)
                    .and_then(parse_status)
                    .ok_or("Mark each {person} present, absent, late or on leave.")?,
            ),
        };
        let note = match item.get("note") {
            Some(Value::String(text)) => clean_text(text, NOTE_MAX),
            Some(Value::Number(number)) => clean_text(&number.to_string(), NOTE_MAX),
            _ => String::new(),
        };
        entries.push((student_id.to_owned(), Mark { status, note }));
    }
    Ok(entries)
}

/// The marks to write and the students to clear.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Split {
    /// Student, mark and note to write.
    pub marks: Vec<(String, &'static str, String)>,
    /// Students whose mark is taken back.
    pub cleared: Vec<String>,
}

/// Splits the marks of a save into those to write and those to clear.
///
/// ```
/// use domain_academic::attendance::{Mark, split_marks};
///
/// let entries = vec![
///     ("a".to_owned(), Mark { status: Some("present"), note: String::new() }),
///     ("b".to_owned(), Mark { status: None, note: String::new() }),
/// ];
/// let split = split_marks(&entries);
/// assert_eq!((split.marks.len(), split.cleared), (1, vec!["b".to_owned()]));
/// ```
#[must_use]
pub fn split_marks(entries: &[(String, Mark)]) -> Split {
    let mut split = Split::default();
    for (student_id, entry) in entries {
        match entry.status {
            Some(status) => split
                .marks
                .push((student_id.clone(), status, entry.note.clone())),
            None => split.cleared.push(student_id.clone()),
        }
    }
    split
}

/// What each student named in a save already had, against what the save would make of them: every
/// change, and whether any of them touches a mark that stands, which the reason rule guards. A
/// student with no mark who is left unmarked changes nothing.
///
/// ```
/// use std::collections::HashMap;
/// use domain_academic::attendance::{Mark, Prior, diff_marks};
///
/// let entries = vec![("a".to_owned(), Mark { status: Some("absent"), note: String::new() })];
/// let was = HashMap::from([("a".to_owned(), Prior { status: Some("present".into()), note: String::new() })]);
/// let (changes, standing) = diff_marks(&entries, &was);
/// assert_eq!((changes.len(), standing), (1, true));
/// ```
#[must_use]
pub fn diff_marks<S: BuildHasher>(
    entries: &[(String, Mark)],
    was: &HashMap<String, Prior, S>,
) -> (Vec<MarkChange>, bool) {
    let mut changes = Vec::new();
    let mut touches_standing = false;
    for (student_id, entry) in entries {
        match was.get(student_id) {
            None => {
                if entry.status.is_some() {
                    changes.push(MarkChange {
                        student_id: student_id.clone(),
                        prior_status: None,
                        prior_note: String::new(),
                        new_status: entry.status,
                        new_note: entry.note.clone(),
                    });
                }
            }
            Some(old) => {
                if old.status.as_deref() != entry.status || old.note != entry.note {
                    touches_standing = true;
                    changes.push(MarkChange {
                        student_id: student_id.clone(),
                        prior_status: old.status.clone(),
                        prior_note: old.note.clone(),
                        new_status: entry.status,
                        new_note: entry.note.clone(),
                    });
                }
            }
        }
    }
    (changes, touches_standing)
}

/// What a save carries besides the marks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveOptions {
    /// The revision the caller read.
    pub revision: Option<i64>,
    /// The batch it belongs to, cut to 64 characters.
    pub batch_id: Option<String>,
    /// Why marks that stood were changed.
    pub reason: String,
}

/// Reads what a save carries besides the marks: the register's revision, its batch (an empty one
/// is none) and the reason, cleaned.
///
/// ```
/// use domain_academic::attendance::save_options;
///
/// let options = save_options(Some(3), Some(""), Some("  late   bus "));
/// assert_eq!((options.revision, options.batch_id, options.reason.as_str()), (Some(3), None, "late bus"));
/// ```
#[must_use]
pub fn save_options(
    revision: Option<i64>,
    batch_id: Option<&str>,
    reason: Option<&str>,
) -> SaveOptions {
    SaveOptions {
        revision,
        batch_id: batch_id
            .filter(|id| !id.is_empty())
            .map(|id| cut_utf16(id, BATCH_ID_MAX)),
        reason: clean_text(reason.unwrap_or_default(), REASON_MAX),
    }
}

/// What one changed mark did, without the doer: `changed 2026-01-05 from Present to Absent`.
/// `lesson` names the lesson when the register is a lesson's; it is typed text and is escaped.
///
/// ```
/// use domain_academic::attendance::describe_change;
///
/// assert_eq!(describe_change("2026-01-05", None, Some("present"), None), "marked 2026-01-05 Present");
/// assert_eq!(describe_change("2026-01-05", Some("late"), None, None), "took the 2026-01-05 mark back");
/// assert_eq!(describe_change("2026-01-05", Some("present"), Some("late"), Some("Maths")), "changed 2026-01-05 Maths from Present to Late");
/// ```
#[must_use]
pub fn describe_change(
    date: &str,
    from: Option<&str>,
    to: Option<&str>,
    lesson: Option<&str>,
) -> String {
    let lesson =
        lesson.map_or_default(|name| format!(" {}", domain_core::text::escape_braces(name)));
    match (from, to) {
        (_, None) => format!("took the {date}{lesson} mark back"),
        (None, Some(to)) => format!("marked {date}{lesson} {}", status_label(to)),
        (Some(from), Some(to)) if from == to => format!("edited the {date}{lesson} note"),
        (Some(from), Some(to)) => format!(
            "changed {date}{lesson} from {} to {}",
            status_label(from),
            status_label(to)
        ),
    }
}
