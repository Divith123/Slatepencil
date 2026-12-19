//! What changed on an applicant, as the timeline words it.

use domain_core::{
    names::full_name,
    text::{escape_braces, is_js_space},
};
use serde_json::{Value, json};

use crate::admissions::model::ApplicantRow;

/// The fields of an applicant that the timeline reports changes to, in the order they are told.
const FIELDS: [(&str, &str); 12] = [
    ("name", "name"),
    ("gender", "gender"),
    ("dateOfBirth", "date of birth"),
    ("guardianName", "contact person"),
    ("guardianRelation", "relation to the applicant"),
    ("phone", "phone"),
    ("email", "email"),
    ("address", "address"),
    ("className", "{group} applied for"),
    ("source", "source"),
    ("campaign", "campaign"),
    ("ownerName", "owner"),
];

fn shown(text: &str) -> String {
    text.trim_matches(is_js_space).to_owned()
}

fn read(row: &ApplicantRow, field: &str) -> String {
    let optional = |v: &Option<String>| shown(v.as_deref().unwrap_or_default());
    match field {
        "name" => full_name(&row.first_name, Some(&row.last_name)),
        "gender" => optional(&row.gender),
        "dateOfBirth" => optional(&row.date_of_birth),
        "guardianName" => shown(&row.guardian_name),
        "guardianRelation" => shown(&row.guardian_relation),
        "phone" => shown(&row.phone),
        "email" => shown(&row.email),
        "address" => shown(&row.address),
        "className" => optional(&row.class_name),
        "source" => shown(&row.source),
        "campaign" => shown(&row.campaign),
        "ownerName" => shown(&row.owner_name),
        _ => String::new(),
    }
}

/// One field that differs.
struct Change {
    field: &'static str,
    label: &'static str,
    from: String,
    to: String,
}

/// What the timeline says about an edit: the sentence (a template; what was typed is escaped) and
/// the details that go with it; `None` when nothing the timeline reports changed.
pub(in crate::admissions) fn describe(
    before: &ApplicantRow,
    after: &ApplicantRow,
) -> Option<(String, Value)> {
    let changes: Vec<Change> = FIELDS
        .iter()
        .filter_map(|(field, label)| {
            let (from, to) = (read(before, field), read(after, field));
            (from != to).then_some(Change {
                field,
                label,
                from,
                to,
            })
        })
        .collect();
    let said = match changes.as_slice() {
        [] => return None,
        [only] if only.from.is_empty() => {
            format!("set the {} to {}", only.label, escape_braces(&only.to))
        }
        [only] if only.to.is_empty() => {
            format!(
                "cleared the {} (was {})",
                only.label,
                escape_braces(&only.from)
            )
        }
        [only] => format!(
            "changed the {} from {} to {}",
            only.label,
            escape_braces(&only.from),
            escape_braces(&only.to)
        ),
        many => {
            let mut labels: Vec<&str> = many.iter().map(|c| c.label).collect();
            let last = labels.pop().unwrap_or_default();
            let joined = if labels.is_empty() {
                last.to_owned()
            } else {
                format!("{} and {last}", labels.join(", "))
            };
            format!("updated {} details: {joined}", many.len())
        }
    };
    let details: Vec<Value> = changes
        .iter()
        .map(|c| json!({"field": c.field, "label": c.label, "from": c.from, "to": c.to}))
        .collect();
    Some((said, json!({"changes": details})))
}
