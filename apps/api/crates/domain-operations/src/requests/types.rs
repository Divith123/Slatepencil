//! The kinds of request, their service times and the words for their states.

/// How a type of request ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Approved or declined.
    Decide,
    /// Resolved.
    Resolve,
}

/// What each type of request is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeInfo {
    /// The word the database and the API use.
    pub id: &'static str,
    /// What people call it.
    pub label: &'static str,
    /// What the person is asking for, as a form hint: a phrase template.
    pub hint: &'static str,
    /// Days from being raised to being due; an urgent request gets half.
    pub service_days: i64,
    /// How it ends.
    pub outcome: Outcome,
    /// A request about one student needs one.
    pub needs_student: bool,
    /// A leave also needs its days.
    pub needs_dates: bool,
    /// Read only by its decision owners and the person who raised it.
    pub confidential: bool,
    /// The permission of those who decide it: the people who already own that part of the
    /// institution. A leave goes to those who keep attendance, a fee query to those who keep the
    /// accounts, a complaint to the people who run the institution.
    pub decided_by: &'static str,
}

/// A type of request, by its word.
pub type RequestType = &'static TypeInfo;

/// Every type, in the order the legacy listed them.
pub const TYPES: [TypeInfo; 7] = [
    TypeInfo {
        id: "leave",
        label: "Leave",
        hint: "Days {a person} will be away, and why",
        service_days: 1,
        outcome: Outcome::Decide,
        needs_student: true,
        needs_dates: true,
        confidential: false,
        decided_by: "attendance.edit",
    },
    TypeInfo {
        id: "certificate",
        label: "Certificate or letter",
        hint: "A transfer certificate, a letter confirming enrolment or any letter from the {institution}",
        service_days: 5,
        outcome: Outcome::Resolve,
        needs_student: true,
        needs_dates: false,
        confidential: false,
        decided_by: "certificates.edit",
    },
    TypeInfo {
        id: "fee",
        label: "Fee query",
        hint: "A concession, an instalment plan or a question about a bill",
        service_days: 3,
        outcome: Outcome::Decide,
        needs_student: true,
        needs_dates: false,
        confidential: false,
        decided_by: "fees.edit",
    },
    TypeInfo {
        id: "transport",
        label: "Transport change",
        hint: "A new stop, a route change or stopping the bus",
        service_days: 5,
        outcome: Outcome::Decide,
        needs_student: true,
        needs_dates: false,
        confidential: false,
        decided_by: "transport.edit",
    },
    TypeInfo {
        id: "records",
        label: "Correct details",
        hint: "A wrong name, date of birth, address or phone number",
        service_days: 3,
        outcome: Outcome::Resolve,
        needs_student: true,
        needs_dates: false,
        confidential: false,
        decided_by: "students.edit",
    },
    TypeInfo {
        id: "complaint",
        label: "Complaint",
        hint: "Something that went wrong, for the {head} to look into",
        service_days: 7,
        outcome: Outcome::Resolve,
        needs_student: false,
        needs_dates: false,
        confidential: true,
        decided_by: "settings.workspace",
    },
    TypeInfo {
        id: "other",
        label: "General",
        hint: "Anything else",
        service_days: 5,
        outcome: Outcome::Resolve,
        needs_student: false,
        needs_dates: false,
        confidential: false,
        decided_by: "students.edit",
    },
];

/// The word of every type, in the order of [`TYPES`].
pub const TYPE_IDS: [&str; 7] = [
    "leave",
    "certificate",
    "fee",
    "transport",
    "records",
    "complaint",
    "other",
];

/// What a type is; `None` for a word that is not one.
///
/// ```
/// use domain_operations::requests::type_info;
///
/// assert!(type_info("complaint").is_some_and(|t| t.confidential));
/// assert!(type_info("nonsense").is_none());
/// ```
#[must_use]
pub fn type_info(id: &str) -> Option<&'static TypeInfo> {
    TYPES.iter().find(|info| info.id == id)
}

/// Every state a request can be in.
pub const STATUSES: [&str; 6] = [
    "open",
    "in-progress",
    "approved",
    "declined",
    "resolved",
    "withdrawn",
];

/// A state in words.
///
/// ```
/// use domain_operations::requests::status_label;
///
/// assert_eq!(status_label("in-progress"), "In progress");
/// ```
#[must_use]
pub fn status_label(status: &str) -> &'static str {
    match status {
        "open" => "Open",
        "in-progress" => "In progress",
        "approved" => "Approved",
        "declined" => "Declined",
        "resolved" => "Resolved",
        "withdrawn" => "Withdrawn",
        _ => "",
    }
}

/// Still waiting for the institution.
///
/// ```
/// use domain_operations::requests::is_open;
///
/// assert!(is_open("in-progress"));
/// assert!(!is_open("withdrawn"));
/// ```
#[must_use]
pub fn is_open(status: &str) -> bool {
    matches!(status, "open" | "in-progress")
}

/// Open and past its due day, on the institution's calendar.
///
/// ```
/// use domain_operations::requests::is_overdue;
///
/// assert!(is_overdue("open", "2026-11-01", "2026-11-02"));
/// assert!(!is_overdue("open", "2026-11-02", "2026-11-02"));
/// ```
#[must_use]
pub fn is_overdue(status: &str, due_on: &str, today: &str) -> bool {
    is_open(status) && due_on < today
}

/// Days a request has before it is due: an urgent request gets half, never less than a day.
///
/// ```
/// use domain_operations::requests::{service_days_of, type_info};
///
/// let certificate = type_info("certificate").unwrap();
/// assert_eq!(service_days_of(certificate, "normal"), 5);
/// assert_eq!(service_days_of(certificate, "urgent"), 2);
/// ```
#[must_use]
pub fn service_days_of(info: &TypeInfo, priority: &str) -> i64 {
    if priority == "urgent" {
        (info.service_days / 2).max(1)
    } else {
        info.service_days
    }
}

/// The request number a search names: `42`, `0042`, `req42` or `REQ-0042`, one to nine digits.
///
/// ```
/// use domain_operations::requests::request_number;
///
/// assert_eq!(request_number("REQ-0042"), Some(42));
/// assert_eq!(request_number("req7"), Some(7));
/// assert_eq!(request_number("0"), Some(0));
/// assert_eq!(request_number("1234567890"), None);
/// assert_eq!(request_number("lost umbrella"), None);
/// ```
#[must_use]
pub fn request_number(text: &str) -> Option<i32> {
    let rest = match text.get(..3) {
        Some(prefix) if prefix.eq_ignore_ascii_case("req") => {
            let after = text.get(3..).unwrap_or_default();
            after.strip_prefix('-').unwrap_or(after)
        }
        _ => text,
    };
    if rest.is_empty() || !rest.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let significant = rest.trim_start_matches('0');
    if significant.len() > 9 {
        return None;
    }
    if significant.is_empty() {
        Some(0)
    } else {
        significant.parse().ok()
    }
}

/// `REQ-0042`: the number people quote on the phone.
///
/// ```
/// use domain_operations::requests::request_label;
///
/// assert_eq!(request_label(7), "REQ-0007");
/// assert_eq!(request_label(12345), "REQ-12345");
/// ```
#[must_use]
pub fn request_label(number: i64) -> String {
    format!("REQ-{number:04}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_are_the_types_in_order() {
        let ids: Vec<&str> = TYPES.iter().map(|t| t.id).collect();
        assert_eq!(ids, TYPE_IDS);
    }

    #[test]
    fn only_a_complaint_is_confidential_and_a_leave_needs_a_student_and_days() {
        assert_eq!(TYPES.iter().filter(|t| t.confidential).count(), 1);
        let leave = type_info("leave").unwrap();
        assert!(leave.needs_student && leave.needs_dates);
        assert_eq!(service_days_of(type_info("leave").unwrap(), "urgent"), 1);
    }
}
