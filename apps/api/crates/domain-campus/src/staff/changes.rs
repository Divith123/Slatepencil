//! What differs between a staff member before and after an edit, as the timeline words it.

use domain_core::{
    names::full_name,
    text::{escape_braces, is_js_space},
};
use serde::Serialize;

/// The fields of a staff member the timeline reports changes to, in the order they are told.
const FIELDS: [(&str, &str); 13] = [
    ("name", "name"),
    ("employeeId", "employee ID"),
    ("category", "type of work"),
    ("designation", "designation"),
    ("department", "department"),
    ("status", "status"),
    ("gender", "gender"),
    ("dateOfBirth", "date of birth"),
    ("joinedOn", "joining date"),
    ("phone", "phone"),
    ("email", "email"),
    ("address", "address"),
    ("qualification", "qualification"),
];

/// A staff record as the timeline reads it.
#[derive(Debug, Clone, Default)]
pub struct StaffView {
    /// Given names.
    pub first_name: String,
    /// Family name.
    pub last_name: String,
    /// The institution's own number.
    pub employee_id: Option<String>,
    /// Type of work.
    pub category: String,
    /// Title.
    pub designation: String,
    /// Team.
    pub department: String,
    /// Employment status.
    pub status: String,
    /// Gender.
    pub gender: Option<String>,
    /// `YYYY-MM-DD`.
    pub date_of_birth: Option<String>,
    /// `YYYY-MM-DD`.
    pub joined_on: Option<String>,
    /// Phone.
    pub phone: String,
    /// Email.
    pub email: String,
    /// Address.
    pub address: String,
    /// Qualification.
    pub qualification: String,
}

/// One field that changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FieldChange {
    /// The field.
    pub field: String,
    /// How the timeline names it.
    pub label: String,
    /// Before.
    pub from: String,
    /// After.
    pub to: String,
}

fn shown(value: Option<&str>) -> &str {
    value.unwrap_or_default().trim_matches(is_js_space)
}

fn read(view: &StaffView, field: &str) -> String {
    let value = match field {
        "name" => return full_name(&view.first_name, Some(&view.last_name)),
        "employeeId" => shown(view.employee_id.as_deref()),
        "category" => shown(Some(&view.category)),
        "designation" => shown(Some(&view.designation)),
        "department" => shown(Some(&view.department)),
        "status" => shown(Some(&view.status)),
        "gender" => shown(view.gender.as_deref()),
        "dateOfBirth" => shown(view.date_of_birth.as_deref()),
        "joinedOn" => shown(view.joined_on.as_deref()),
        "phone" => shown(Some(&view.phone)),
        "email" => shown(Some(&view.email)),
        "address" => shown(Some(&view.address)),
        "qualification" => shown(Some(&view.qualification)),
        _ => "",
    };
    match value {
        "on-leave" => "on leave",
        other => other,
    }
    .to_owned()
}

/// What differs between a staff member before and after an edit.
///
/// ```
/// use domain_campus::staff::{StaffView, staff_changes};
///
/// let before = StaffView { first_name: "Meera".into(), status: "active".into(), ..StaffView::default() };
/// let after = StaffView { status: "on-leave".into(), ..before.clone() };
/// let changes = staff_changes(&before, &after);
/// assert_eq!((changes[0].label.as_str(), changes[0].from.as_str(), changes[0].to.as_str()), ("status", "active", "on leave"));
/// ```
#[must_use]
pub fn staff_changes(before: &StaffView, after: &StaffView) -> Vec<FieldChange> {
    FIELDS
        .iter()
        .filter_map(|(field, label)| {
            let (from, to) = (read(before, field), read(after, field));
            (from != to).then(|| FieldChange {
                field: (*field).to_owned(),
                label: (*label).to_owned(),
                from,
                to,
            })
        })
        .collect()
}

/// `changed the status from active to on leave`, or `updated 3 details: name, phone and email`.
/// The labels are templates and go in as they are; the values were typed and are escaped.
///
/// ```
/// use domain_campus::staff::{FieldChange, describe_changes};
///
/// let one = |from: &str, to: &str| vec![FieldChange { field: "phone".into(), label: "phone".into(), from: from.into(), to: to.into() }];
/// assert_eq!(describe_changes(&one("", "98765")), "set the phone to 98765");
/// assert_eq!(describe_changes(&one("98765", "")), "cleared the phone (was 98765)");
/// assert_eq!(describe_changes(&one("1", "2")), "changed the phone from 1 to 2");
/// ```
#[must_use]
pub fn describe_changes(changes: &[FieldChange]) -> String {
    if let [only] = changes {
        return if only.from.is_empty() {
            format!("set the {} to {}", only.label, escape_braces(&only.to))
        } else if only.to.is_empty() {
            format!(
                "cleared the {} (was {})",
                only.label,
                escape_braces(&only.from)
            )
        } else {
            format!(
                "changed the {} from {} to {}",
                only.label,
                escape_braces(&only.from),
                escape_braces(&only.to)
            )
        };
    }
    let mut labels: Vec<&str> = changes.iter().map(|c| c.label.as_str()).collect();
    let last = labels.pop().unwrap_or_default();
    let joined = if labels.is_empty() {
        last.to_owned()
    } else {
        format!("{} and {last}", labels.join(", "))
    };
    format!("updated {} details: {joined}", changes.len())
}
