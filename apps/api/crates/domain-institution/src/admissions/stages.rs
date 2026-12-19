//! The stages of an application and the rules for moving between them.

use domain_core::text::is_js_space;

/// Every stage, along the road an application takes.
pub const STAGES: [&str; 7] = [
    "enquiry",
    "applied",
    "offered",
    "accepted",
    "enrolled",
    "declined",
    "withdrawn",
];

/// The stages in which an offer is standing, and so holds a seat.
pub const HOLDING: [&str; 2] = ["offered", "accepted"];

const OPEN: [&str; 4] = ["enquiry", "applied", "offered", "accepted"];

/// Whether text names a stage.
///
/// ```
/// use domain_institution::admissions::is_stage;
///
/// assert!(is_stage("offered"));
/// assert!(!is_stage("Offered"));
/// ```
#[must_use]
pub fn is_stage(value: &str) -> bool {
    STAGES.contains(&value)
}

/// Whether the application is still going; the other stages are over, one way or another.
///
/// ```
/// use domain_institution::admissions::is_open;
///
/// assert!(is_open("accepted"));
/// assert!(!is_open("declined"));
/// ```
#[must_use]
pub fn is_open(stage: &str) -> bool {
    OPEN.contains(&stage)
}

/// Where an applicant may move from each stage. The ordinary road is forward one step; any open
/// stage can end in a decline or a withdrawal; a mistake can be undone by a step back; and an
/// ended application can be opened again. Enrolling is not a move: it makes a student, so nothing
/// else may arrive at `enrolled`.
///
/// ```
/// use domain_institution::admissions::next_stages;
///
/// assert_eq!(next_stages("declined"), ["applied"]);
/// assert!(next_stages("enrolled").is_empty());
/// ```
#[must_use]
pub fn next_stages(from: &str) -> &'static [&'static str] {
    match from {
        "enquiry" => &["applied", "declined", "withdrawn"],
        "applied" => &["offered", "enquiry", "declined", "withdrawn"],
        "offered" => &["accepted", "applied", "declined", "withdrawn"],
        "accepted" => &["offered", "declined", "withdrawn"],
        "declined" => &["applied"],
        "withdrawn" => &["enquiry"],
        _ => &[],
    }
}

/// Whether an applicant at `from` may be moved to `to`.
///
/// ```
/// use domain_institution::admissions::can_move;
///
/// assert!(can_move("enquiry", "applied"));
/// assert!(!can_move("enquiry", "offered"));
/// ```
#[must_use]
pub fn can_move(from: &str, to: &str) -> bool {
    next_stages(from).contains(&to)
}

/// What an applicant has when a move is attempted, so the rules can be checked without a database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplicantFacts {
    /// The phone number as stored.
    pub phone: String,
    /// The email address as stored.
    pub email: String,
    /// Whether a group has been chosen.
    pub has_class: bool,
    /// Whether a section has been chosen for the offer.
    pub has_offer_section: bool,
    /// Papers still to come: required or received but not yet verified.
    pub unverified_documents: i64,
    /// Papers on the checklist.
    pub total_documents: i64,
}

fn blank(text: &str) -> bool {
    text.trim_matches(is_js_space).is_empty()
}

/// A reason a move is refused, in words for the person; `None` when nothing stands in the way.
/// `reason` is the note that came with the move.
///
/// ```
/// use domain_institution::admissions::{ApplicantFacts, why_not};
///
/// let facts = ApplicantFacts {
///     phone: String::new(),
///     email: String::new(),
///     has_class: true,
///     has_offer_section: false,
///     unverified_documents: 0,
///     total_documents: 0,
/// };
/// assert_eq!(
///     why_not("enquiry", "applied", &facts, "").as_deref(),
///     Some("Add a phone number or an email address, so the family can be reached.")
/// );
/// assert_eq!(why_not("enquiry", "enquiry", &facts, "").as_deref(), Some("They are already at that stage."));
/// ```
#[must_use]
pub fn why_not(from: &str, to: &str, facts: &ApplicantFacts, reason: &str) -> Option<String> {
    if from == to {
        return Some("They are already at that stage.".to_owned());
    }
    if to == "enrolled" {
        return Some("Enrol them to make them {a person}; it cannot be set by hand.".to_owned());
    }
    if !can_move(from, to) {
        return Some(format!("An application cannot go from {from} to {to}."));
    }
    if to == "applied" && from == "enquiry" {
        if blank(&facts.phone) && blank(&facts.email) {
            return Some(
                "Add a phone number or an email address, so the family can be reached.".to_owned(),
            );
        }
        if !facts.has_class {
            return Some("Choose what they are applying for.".to_owned());
        }
    }
    if to == "offered" && from == "applied" {
        if !facts.has_offer_section {
            return Some("Choose the {section} to offer a place in.".to_owned());
        }
        if facts.total_documents > 0 && facts.unverified_documents > 0 {
            return Some(format!(
                "{} of {} papers are still to be checked.",
                facts.unverified_documents, facts.total_documents
            ));
        }
    }
    if (to == "declined" || to == "withdrawn") && blank(reason) {
        return Some(
            if to == "declined" {
                "Say why the place is declined."
            } else {
                "Say why they are withdrawing."
            }
            .to_owned(),
        );
    }
    None
}

/// The fields a move changes besides the stage.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
// `Some(None)` is "set to null", which is not the same as "leave alone".
#[allow(clippy::option_option)]
pub struct Effects {
    /// A new day the application was made, or `Some(None)` to clear it.
    pub applied_on: Option<Option<String>>,
    /// A new day the offer was made, or `Some(None)` to clear it.
    pub offered_on: Option<Option<String>>,
    /// The offer's section is taken back.
    pub clear_offer_section: bool,
    /// The reason an ended application carried is cleared.
    pub clear_closed_reason: bool,
}

/// The fields a move changes besides the stage, so the same rule is applied wherever it happens.
///
/// ```
/// use domain_institution::admissions::effects_of;
///
/// let e = effects_of("enquiry", "applied", "2026-11-06");
/// assert_eq!(e.applied_on, Some(Some("2026-11-06".to_owned())));
/// assert!(effects_of("offered", "applied", "2026-11-06").clear_offer_section);
/// ```
#[must_use]
pub fn effects_of(from: &str, to: &str, today: &str) -> Effects {
    let mut effects = Effects::default();
    if to == "applied" && from == "enquiry" {
        effects.applied_on = Some(Some(today.to_owned()));
    }
    if to == "offered" {
        effects.offered_on = Some(Some(today.to_owned()));
    }
    if to == "applied" && from == "offered" {
        effects.offered_on = Some(None);
        effects.clear_offer_section = true;
    }
    if to == "enquiry" {
        effects.applied_on = Some(None);
    }
    if !is_open(from) && is_open(to) {
        effects.clear_closed_reason = true;
    }
    effects
}

/// Seats left in a section. Every student in it takes one, and so does every offer still standing
/// that has not yet become a student. No capacity means no limit.
///
/// ```
/// use domain_institution::admissions::seats_left;
///
/// assert_eq!(seats_left(Some(30), 28, 1), Some(1));
/// assert_eq!(seats_left(None, 99, 99), None);
/// ```
#[must_use]
pub fn seats_left(capacity: Option<i64>, students: i64, open_offers: i64) -> Option<i64> {
    capacity.map(|c| c - students - open_offers)
}

/// Whether one more seat can be promised, given what the section already holds.
///
/// ```
/// use domain_institution::admissions::has_seat;
///
/// assert!(has_seat(Some(30), 28, 1));
/// assert!(!has_seat(Some(30), 29, 1));
/// assert!(has_seat(None, 0, 0));
/// ```
#[must_use]
pub fn has_seat(capacity: Option<i64>, students: i64, open_offers: i64) -> bool {
    seats_left(capacity, students, open_offers).is_none_or(|left| left > 0)
}
