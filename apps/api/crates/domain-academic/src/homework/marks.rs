//! What a mark may do to a learner's work, and what it leaves on the row.

use domain_core::text::is_js_space;

use super::bumps_turn;

/// What a mark says about the hand-in day.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum HandedOn {
    /// Not mentioned: the day on the row stands.
    #[default]
    Unsaid,
    /// Sent as `null`.
    Cleared,
    /// Sent as this day.
    On(String),
}

/// One learner's mark, as the person recording it sends it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkInput {
    /// The state the work should end in.
    pub state: String,
    /// The day the work was handed in.
    pub handed_on: HandedOn,
    /// The learner's note, or the reason for an excuse.
    pub note: Option<String>,
    /// The feedback.
    pub feedback: Option<String>,
}

/// What a submission row holds now, as the move validator needs it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MarkState {
    /// The hand-in day.
    pub handed_on: Option<String>,
    /// The note.
    pub note: String,
    /// The feedback.
    pub feedback: String,
}

fn blank(text: &str) -> bool {
    text.trim_matches(is_js_space).is_empty()
}

fn day_shaped(text: &str) -> bool {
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

/// What is wrong with a mark before it is applied, in words for the person recording it. `from` is
/// the state the row is in now; `mark.state` is the one it should end in. An empty list means the
/// mark can be applied. The one move it refuses outright, returned work excused, comes back as the
/// only problem; the API answers it with a conflict.
///
/// ```
/// use domain_academic::homework::{HandedOn, MarkInput, MarkState, homework_mark_problems};
///
/// let mark = MarkInput { state: "returned".into(), handed_on: HandedOn::Unsaid, note: None, feedback: None };
/// let current = MarkState { handed_on: Some("2026-02-01".into()), ..MarkState::default() };
/// assert_eq!(homework_mark_problems("submitted", &mark, &current, "2026-02-02"), ["Returning work needs feedback for the learner."]);
/// ```
#[must_use]
pub fn homework_mark_problems(
    from: &str,
    mark: &MarkInput,
    current: &MarkState,
    today: &str,
) -> Vec<&'static str> {
    let to = mark.state.as_str();
    if from == "returned" && to == "excused" {
        return vec!["Work that has been returned cannot be excused — take the return back first."];
    }
    let mut problems = Vec::new();
    let handed_on: Option<&str> = match &mark.handed_on {
        HandedOn::Unsaid => current.handed_on.as_deref(),
        HandedOn::Cleared => None,
        HandedOn::On(day) => Some(day),
    };
    let feedback = mark.feedback.as_deref().unwrap_or(&current.feedback);
    if handed_on.is_some_and(|day| !day_shaped(day)) {
        problems.push("Write the hand-in day as YYYY-MM-DD.");
    }
    if handed_on.is_some_and(|day| day > today) {
        problems.push("The hand-in day cannot be after today.");
    }
    let said = |text: &Option<String>| text.as_deref().is_some_and(|t| !blank(t));
    let has_day = matches!(mark.handed_on, HandedOn::On(_));
    if to == "assigned" {
        if has_day {
            problems.push("Assigned work has no hand-in to keep.");
        }
        if said(&mark.note) {
            problems.push("Assigned work has no note to keep.");
        }
        if said(&mark.feedback) {
            problems.push("Assigned work has no feedback to keep.");
        }
    }
    if to == "submitted" || to == "returned" {
        if handed_on.is_none() {
            problems.push("Record the day the work was handed in.");
        }
        if to == "returned" && blank(feedback) {
            problems.push("Returning work needs feedback for the learner.");
        }
        if to == "submitted" && said(&mark.feedback) {
            problems.push("Feedback is recorded when the work is returned.");
        }
        if to == "returned" && said(&mark.note) {
            problems.push("The learner's note is kept from the hand-in.");
        }
    }
    if to == "excused" {
        if !said(&mark.note) {
            problems.push("Excusing work needs a reason.");
        }
        if has_day {
            problems.push("An excused submission keeps no hand-in day.");
        }
        if said(&mark.feedback) {
            problems.push("An excused submission keeps no feedback.");
        }
    }
    problems
}

/// Everything a submission row holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Submission {
    /// The state.
    pub state: String,
    /// How many hand-in cycles the work has had.
    pub turn: i32,
    /// The hand-in day.
    pub handed_on: Option<String>,
    /// The note.
    pub note: String,
    /// The feedback.
    pub feedback: String,
    /// When it was returned (a UTC moment, ISO 8601).
    pub returned_at: Option<String>,
    /// Who returned it.
    pub returned_by_id: Option<String>,
    /// Their name.
    pub returned_by_name: String,
}

/// The values a mark writes onto a submission row.
pub type MarkPatch = Submission;

impl Submission {
    /// A learner whose work has not been touched.
    #[must_use]
    pub fn untouched() -> Self {
        Self {
            state: "assigned".to_owned(),
            turn: 0,
            handed_on: None,
            note: String::new(),
            feedback: String::new(),
            returned_at: None,
            returned_by_id: None,
            returned_by_name: String::new(),
        }
    }
}

/// What a mark leaves on a row. A mark into `assigned` takes the work back (the hand-in, the note,
/// the feedback and the return all go, and the cycle count stays, so a re-submission is still known
/// as one). A mark into `returned` stamps the return only when the work enters that state, so
/// correcting the feedback of returned work never rewrites when it was returned. Call
/// [`homework_mark_problems`] first: it refuses every move whose fields this would guess at.
///
/// ```
/// use domain_academic::homework::{HandedOn, MarkInput, Submission, apply_mark};
///
/// let mark = MarkInput { state: "submitted".into(), handed_on: HandedOn::On("2026-02-01".into()), note: Some("late bus".into()), feedback: None };
/// let patch = apply_mark("assigned", &Submission::untouched(), &mark, ("m1", "Ms Rao", "2026-02-02T00:00:00.000Z"));
/// assert_eq!((patch.state.as_str(), patch.turn, patch.note.as_str()), ("submitted", 1, "late bus"));
/// ```
#[must_use]
pub fn apply_mark(
    from: &str,
    current: &Submission,
    mark: &MarkInput,
    evaluator: (&str, &str, &str),
) -> MarkPatch {
    let to = mark.state.as_str();
    let turn = current.turn + i32::from(bumps_turn(from, to));
    let handed_on = || match &mark.handed_on {
        HandedOn::On(day) => Some(day.clone()),
        HandedOn::Unsaid | HandedOn::Cleared => current.handed_on.clone(),
    };
    let untouched = Submission {
        state: to.to_owned(),
        turn,
        ..Submission::untouched()
    };
    match to {
        "assigned" => untouched,
        "submitted" => Submission {
            handed_on: handed_on(),
            note: mark.note.clone().unwrap_or_else(|| current.note.clone()),
            ..untouched
        },
        "returned" => {
            let entering = from != "returned";
            Submission {
                handed_on: handed_on(),
                note: current.note.clone(),
                feedback: mark
                    .feedback
                    .clone()
                    .unwrap_or_else(|| current.feedback.clone()),
                returned_at: if entering {
                    Some(evaluator.2.to_owned())
                } else {
                    current.returned_at.clone()
                },
                returned_by_id: if entering {
                    Some(evaluator.0.to_owned())
                } else {
                    current.returned_by_id.clone()
                },
                returned_by_name: if entering {
                    evaluator.1.to_owned()
                } else {
                    current.returned_by_name.clone()
                },
                ..untouched
            }
        }
        _ => Submission {
            note: mark.note.clone().unwrap_or_default(),
            ..untouched
        },
    }
}
