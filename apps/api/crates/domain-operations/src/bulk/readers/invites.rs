//! The members import's row reader: people to invite, each with a role.

use std::collections::{HashMap, HashSet};

use serde::Serialize;
use serde_json::Value;

use crate::bulk::shared::cells::{RowProblem, read_source};
use crate::js::trim;

/// The most people in one file.
pub const INVITES_MAX_ROWS: usize = 200;

/// A role a person may be invited as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InviteRole<'a> {
    /// The role's id.
    pub id: &'a str,
    /// What it is called on screen.
    pub label: &'a str,
}

fn dashed(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_run = false;
    for c in text.chars() {
        if domain_core::text::is_js_space(c) || c == '_' {
            if !in_run {
                out.push('-');
            }
            in_run = true;
        } else {
            in_run = false;
            out.push(c);
        }
    }
    out
}

/// A role as a person writes it: the id or the label, any case ("front-desk", "Front desk"). Blank
/// is `default`; `None` when it names no role in `assignable`.
///
/// ```
/// use domain_operations::bulk::{InviteRole, read_role};
///
/// let roles = [InviteRole { id: "front-desk", label: "Front desk" }];
/// assert_eq!(read_role("FRONT desk", &roles, "staff"), Some("front-desk".to_owned()));
/// assert_eq!(read_role("", &roles, "staff"), Some("staff".to_owned()));
/// assert_eq!(read_role("cook", &roles, "staff"), None);
/// ```
#[must_use]
pub fn read_role(text: &str, assignable: &[InviteRole<'_>], default: &str) -> Option<String> {
    let typed = dashed(&trim(text).to_lowercase());
    if typed.is_empty() {
        return Some(default.to_owned());
    }
    assignable
        .iter()
        .find(|role| role.id == typed || dashed(&role.label.to_lowercase()) == typed)
        .map(|role| role.id.to_owned())
}

/// One person to invite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedInviteRow {
    /// The row's line.
    pub line: i64,
    /// Their address, in lower case.
    pub email: String,
    /// The role they will have.
    pub role: String,
}

/// Reads a row of people to invite: an email, and the role they will have.
///
/// # Errors
///
/// The row's line and the sentence that says what is wrong.
///
/// ```
/// use domain_operations::bulk::{InviteRole, invite_row};
/// use serde_json::json;
///
/// let roles = [InviteRole { id: "teacher", label: "Teacher" }];
/// let row = invite_row(&json!({"email": "A@B.CO", "role": "Teacher"}), 0, &roles, "teacher").unwrap();
/// assert_eq!(row.email, "a@b.co");
/// ```
pub fn invite_row(
    raw: &Value,
    index: usize,
    assignable: &[InviteRole<'_>],
    default: &str,
) -> Result<ParsedInviteRow, RowProblem> {
    let (cells, line) = read_source(raw, index);
    let fail = |message: String| RowProblem { line, message };
    let typed = cells.field("email", 254);
    if typed.is_empty() {
        return Err(fail("The email is missing.".to_owned()));
    }
    let email = cells
        .email("email")
        .filter(|e| !e.is_empty())
        .ok_or_else(|| fail(format!("\"{typed}\" is not an email address.")))?;
    let role_text = cells.field("role", 40);
    let Some(role) = read_role(&role_text, assignable, default) else {
        let names: Vec<&str> = assignable.iter().map(|r| r.label).collect();
        return Err(fail(format!(
            "Role \"{role_text}\" is not one of {}.",
            names.join(", ")
        )));
    };
    Ok(ParsedInviteRow {
        line,
        email: email.to_lowercase(),
        role,
    })
}

/// What the invitations come to once set against the people who already belong.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvitePlan {
    /// Who to invite.
    pub to_invite: Vec<ParsedInviteRow>,
    /// People who already belong.
    pub already_there: usize,
    /// What is wrong.
    pub problems: Vec<RowProblem>,
}

/// Sets the invitations against the people who already belong. Someone already in the institution
/// is left alone. The same address twice is a problem only if the roles differ; the first wins when
/// they agree.
#[must_use]
pub fn plan_invites(rows: &[ParsedInviteRow], members: &HashSet<String>) -> InvitePlan {
    let mut first: HashMap<&str, &ParsedInviteRow> = HashMap::new();
    let mut plan = InvitePlan {
        to_invite: Vec::new(),
        already_there: 0,
        problems: Vec::new(),
    };
    for row in rows {
        if members.contains(&row.email) {
            plan.already_there += 1;
            continue;
        }
        match first.get(row.email.as_str()) {
            None => {
                first.insert(row.email.as_str(), row);
                plan.to_invite.push(row.clone());
            }
            Some(earlier) if earlier.role != row.role => plan.problems.push(RowProblem {
                line: row.line,
                message: format!(
                    "{} is listed with two roles (line {} and here). Keep one.",
                    row.email, earlier.line
                ),
            }),
            Some(_) => {}
        }
    }
    plan
}
