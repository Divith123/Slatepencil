//! What a note, a task and a meeting may hold, read from a request that passed the pipe. The
//! rules of the legacy `records/fields.ts`; `tests/parity/platform/records_fields.rs` holds them to it.

use domain_academic::timetable::{parse_iso_date, parse_time, to_minutes};
use domain_core::text::{clean_text, cut_utf16, is_js_space};
use serde_json::{Map, Value};

const TITLE_MAX: usize = 120;
const NOTE_MAX: usize = 10_000;
const TASK_BODY_MAX: usize = 4_000;
const MEETING_NOTES_MAX: usize = 5_000;
const ATTENDEES_MAX: usize = 20;

/// The states a task goes through.
pub const TASK_STATUSES: [&str; 3] = ["todo", "in-progress", "done"];
/// The states a meeting goes through.
pub const MEETING_STATUSES: [&str; 3] = ["scheduled", "completed", "cancelled"];

/// `cleanText(input, max)`: text, or a number written out, with spacing collapsed and trimmed;
/// anything else is empty.
fn clean(value: Option<&Value>, max: usize) -> String {
    match value {
        Some(Value::String(text)) => clean_text(text, max),
        Some(Value::Number(number)) => clean_text(&number.to_string(), max),
        _ => String::new(),
    }
}

/// `cleanBody(input, max)`: line breaks stay, so paragraphs and lists survive, but trailing spaces
/// go, runs of blank lines shrink to one, and the ends are trimmed.
///
/// ```
/// use api::records::clean_body;
///
/// assert_eq!(clean_body("a  \r\n\r\n\r\n\r\nb\t \n", 100), "a\n\nb");
/// assert_eq!(clean_body("abcdef", 3), "abc");
/// ```
#[must_use]
pub fn clean_body(input: &str, max: usize) -> String {
    let unified: Vec<char> = input
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .chars()
        .collect();
    // `/[^\S\n]+$/gm`: whitespace other than a line break, up to the end of a line. `$` also
    // matches before U+2028 and U+2029, which are themselves such whitespace, so inside a run
    // followed by text everything before the last of them goes.
    let in_run = |c: char| c != '\n' && is_js_space(c);
    let mut tidied = String::with_capacity(unified.len());
    let mut at = 0;
    while let Some(&c) = unified.get(at) {
        if !in_run(c) {
            tidied.push(c);
            at += 1;
            continue;
        }
        let end = at + unified.iter().skip(at).take_while(|c| in_run(**c)).count();
        let run = unified.get(at..end).unwrap_or_default();
        if unified.get(end).is_some_and(|c| *c != '\n') {
            let from = run
                .iter()
                .rposition(|c| matches!(c, '\u{2028}' | '\u{2029}'))
                .unwrap_or(0);
            tidied.extend(run.iter().skip(from));
        }
        at = end;
    }
    let mut squeezed = String::with_capacity(tidied.len());
    let mut newlines = 0;
    for c in tidied.chars() {
        if c == '\n' {
            newlines += 1;
            if newlines < 3 {
                squeezed.push(c);
            }
        } else {
            newlines = 0;
            squeezed.push(c);
        }
    }
    cut_utf16(squeezed.trim_matches(is_js_space), max)
}

fn body_text(value: Option<&Value>, max: usize) -> String {
    value
        .and_then(Value::as_str)
        .map_or_else(String::new, |text| clean_body(text, max))
}

/// A note's title and text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteValues {
    /// The title; may be empty.
    pub title: String,
    /// The text; may be empty.
    pub body: String,
}

/// A note's title and text. Either may be empty, not both. A change keeps what it leaves out.
///
/// # Errors
///
/// "Write something in the note."
pub fn read_note(
    body: &Map<String, Value>,
    current: Option<(&str, &str)>,
) -> Result<NoteValues, &'static str> {
    let title = if body.contains_key("title") {
        clean(body.get("title"), TITLE_MAX)
    } else {
        current.map_or_default(|c| c.0).to_owned()
    };
    let text = if body.contains_key("body") {
        body_text(body.get("body"), NOTE_MAX)
    } else {
        current.map_or_default(|c| c.1).to_owned()
    };
    if title.is_empty() && text.is_empty() {
        return Err("Write something in the note.");
    }
    Ok(NoteValues { title, body: text })
}

/// The parts of a task a request names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskValues {
    /// A new title.
    pub title: Option<String>,
    /// New text.
    pub body: Option<String>,
    /// A new state.
    pub status: Option<String>,
    /// `Some(None)` clears the due day.
    pub due_on: Option<Option<String>>,
    /// `Some(None)` gives the task to no one.
    pub assignee_id: Option<Option<String>>,
}

/// The parts of a task a request names. A new task needs a title; a change keeps what it leaves
/// out.
///
/// # Errors
///
/// The sentence for the first part that is wrong.
pub fn read_task(body: &Map<String, Value>, creating: bool) -> Result<TaskValues, &'static str> {
    let mut values = TaskValues::default();
    if body.contains_key("title") || creating {
        let title = clean(body.get("title"), TITLE_MAX);
        if title.is_empty() {
            return Err("Give the task a title.");
        }
        values.title = Some(title);
    }
    if body.contains_key("body") {
        values.body = Some(body_text(body.get("body"), TASK_BODY_MAX));
    }
    if let Some(sent) = body.get("status") {
        let status = sent
            .as_str()
            .filter(|s| TASK_STATUSES.contains(s))
            .ok_or("A task is to do, in progress or done.")?;
        values.status = Some(status.to_owned());
    }
    if let Some(sent) = body.get("dueOn") {
        values.due_on = Some(match sent.as_str() {
            _ if sent.is_null() => None,
            Some("") => None,
            Some(text) => Some(parse_iso_date(text).ok_or("Choose a due date.")?.to_owned()),
            None => return Err("Choose a due date."),
        });
    }
    if let Some(sent) = body.get("assigneeId") {
        values.assignee_id = Some(match sent {
            Value::Null => None,
            Value::String(id) if id.is_empty() => None,
            Value::String(id) => Some(id.clone()),
            _ => return Err("Choose who the task is for."),
        });
    }
    Ok(values)
}

/// One person invited to a meeting.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct MeetingAttendee {
    /// Their name.
    pub name: String,
    /// What they do there.
    pub role: String,
}

/// The parts of a meeting a request names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MeetingValues {
    /// A new title.
    pub title: Option<String>,
    /// The day, `YYYY-MM-DD`.
    pub held_on: Option<String>,
    /// When it starts, `HH:MM`.
    pub start_time: Option<String>,
    /// When it ends, `HH:MM`.
    pub end_time: Option<String>,
    /// Where.
    pub location: Option<String>,
    /// A new state.
    pub status: Option<String>,
    /// The agenda or minutes.
    pub notes: Option<String>,
    /// Who is invited.
    pub attendees: Option<Vec<MeetingAttendee>>,
}

impl MeetingValues {
    /// Whether the request named nothing at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }
}

/// The parts of a meeting a request names; a new one needs a title, a day and the hours.
///
/// # Errors
///
/// The sentence for the first part that is wrong.
pub fn read_meeting(
    body: &Map<String, Value>,
    creating: bool,
    current: Option<(&str, &str)>,
) -> Result<MeetingValues, String> {
    let mut values = MeetingValues::default();
    if body.contains_key("title") || creating {
        let title = clean(body.get("title"), TITLE_MAX);
        if title.is_empty() {
            return Err("Give the meeting a title.".to_owned());
        }
        values.title = Some(title);
    }
    if body.contains_key("heldOn") || creating {
        let day = body
            .get("heldOn")
            .and_then(Value::as_str)
            .and_then(parse_iso_date)
            .ok_or("Choose the day of the meeting.")?;
        values.held_on = Some(day.to_owned());
    }
    if body.contains_key("startTime") || creating {
        values.start_time = Some(
            body.get("startTime")
                .and_then(Value::as_str)
                .and_then(parse_time)
                .ok_or("Enter when the meeting starts, like 10:30.")?,
        );
    }
    if body.contains_key("endTime") || creating {
        values.end_time = Some(
            body.get("endTime")
                .and_then(Value::as_str)
                .and_then(parse_time)
                .ok_or("Enter when the meeting ends, like 11:15.")?,
        );
    }
    let start = values.start_time.as_deref().or(current.map(|c| c.0));
    let end = values.end_time.as_deref().or(current.map(|c| c.1));
    if let (Some(start), Some(end)) = (start, end)
        && to_minutes(end) <= to_minutes(start)
    {
        return Err("The meeting must end after it starts.".to_owned());
    }
    if body.contains_key("location") {
        values.location = Some(clean(body.get("location"), TITLE_MAX));
    }
    if body.contains_key("notes") {
        values.notes = Some(body_text(body.get("notes"), MEETING_NOTES_MAX));
    }
    if let Some(sent) = body.get("status") {
        let status = sent
            .as_str()
            .filter(|s| MEETING_STATUSES.contains(s))
            .ok_or("A meeting is scheduled, completed or cancelled.")?;
        values.status = Some(status.to_owned());
    }
    if let Some(sent) = body.get("attendees") {
        let list = sent.as_array().ok_or("Attendees must be a list.")?;
        if list.len() > ATTENDEES_MAX {
            return Err(format!("Invite at most {ATTENDEES_MAX} people."));
        }
        values.attendees = Some(
            list.iter()
                .map(|item| MeetingAttendee {
                    name: clean(item.get("name"), 80),
                    role: clean(item.get("role"), 40),
                })
                .filter(|attendee| !attendee.name.is_empty())
                .collect(),
        );
    }
    Ok(values)
}
