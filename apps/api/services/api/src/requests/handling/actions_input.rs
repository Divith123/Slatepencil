//! The bodies of what staff do with a request: hand it over, decide it, comment on it, escalate it,
//! and a parent's reply (`requests.dto.ts`).

use api_contract::ApiError;
use serde_json::{Map, Value};

use crate::http::{Check, Declared, Test, judge};
use crate::requests::input::{keep, text, trimmed, with_object};

const OUTCOMES: [&str; 3] = ["approved", "declined", "resolved"];

const MEMBER: Declared<'static> = Declared {
    optional: false,
    trim: false,
    number: false,
    checks: &[
        Check::said(Test::IsString, "Choose someone on your team."),
        Check::new(Test::MaxLength(64)),
    ],
};

fn parse_assign(map: &Map<String, Value>) -> Result<Map<String, Value>, ApiError> {
    let mut kept = Map::new();
    if map.get("memberId") == Some(&Value::Null) {
        kept.insert("memberId".to_owned(), Value::Null);
    } else {
        keep(
            &mut kept,
            "memberId",
            judge("memberId", map.get("memberId"), &MEMBER)?,
        );
    }
    Ok(kept)
}

/// The fields of an assignment body that passed (`AssignBody`).
///
/// # Errors
///
/// "Choose someone on your team."
pub fn assign_kept(body: &Value) -> Result<Value, ApiError> {
    with_object(body, parse_assign).map(Value::Object)
}

/// Who a request is handed to (`AssignBody`): a member's id, or `None` for the queue.
///
/// # Errors
///
/// "Choose someone on your team."
pub fn assign_body(body: &Value) -> Result<Option<String>, ApiError> {
    with_object(body, parse_assign).map(|kept| text(&kept, "memberId"))
}

/// How a request ends (`DecisionBody`).
pub struct Decision {
    /// `approved`, `declined` or `resolved`.
    pub outcome: String,
    /// The note, trimmed.
    pub note: String,
}

const OUTCOME: Declared<'static> = Declared {
    optional: false,
    trim: false,
    number: false,
    checks: &[Check::said(Test::IsIn(&OUTCOMES), "Choose how it ends.")],
};
const NOTE: Declared<'static> = trimmed(
    true,
    &[
        Check::new(Test::IsString),
        Check::said(
            Test::MaxLength(1000),
            "Keep the note under 1,000 characters.",
        ),
    ],
);

fn parse_decision(map: &Map<String, Value>) -> Result<Map<String, Value>, ApiError> {
    let mut kept = Map::new();
    keep(
        &mut kept,
        "outcome",
        judge("outcome", map.get("outcome"), &OUTCOME)?,
    );
    keep(&mut kept, "note", judge("note", map.get("note"), &NOTE)?);
    Ok(kept)
}

/// The fields of a decision body that passed (`DecisionBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn decision_kept(body: &Value) -> Result<Value, ApiError> {
    with_object(body, parse_decision).map(Value::Object)
}

/// Approve, decline or resolve, with a note (`DecisionBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn decision_body(body: &Value) -> Result<Decision, ApiError> {
    with_object(body, parse_decision).map(|kept| Decision {
        outcome: text(&kept, "outcome").unwrap_or_default(),
        note: text(&kept, "note").unwrap_or_default(),
    })
}

/// A comment on a request (`CommentBody`).
pub struct Comment {
    /// The comment, trimmed.
    pub body: String,
    /// A note between staff.
    pub internal: bool,
}

const COMMENT: Declared<'static> = trimmed(
    false,
    &[
        Check::new(Test::IsString),
        Check::said(
            Test::MaxLength(2000),
            "Keep the comment under 2,000 characters.",
        ),
    ],
);
const REPLY: Declared<'static> = trimmed(
    false,
    &[
        Check::new(Test::IsString),
        Check::said(
            Test::MaxLength(2000),
            "Keep the reply under 2,000 characters.",
        ),
    ],
);
const REASON: Declared<'static> = trimmed(
    true,
    &[
        Check::new(Test::IsString),
        Check::said(
            Test::MaxLength(500),
            "Keep the reason under 500 characters.",
        ),
    ],
);

fn parse_comment(map: &Map<String, Value>) -> Result<Map<String, Value>, ApiError> {
    let mut kept = Map::new();
    keep(&mut kept, "body", judge("body", map.get("body"), &COMMENT)?);
    match map.get("internal") {
        None => {}
        Some(value @ (Value::Null | Value::Bool(_))) => {
            kept.insert("internal".to_owned(), value.clone());
        }
        Some(_) => return Err(ApiError::invalid("internal must be a boolean value")),
    }
    Ok(kept)
}

/// The fields of a comment body that passed (`CommentBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn comment_kept(body: &Value) -> Result<Value, ApiError> {
    with_object(body, parse_comment).map(Value::Object)
}

/// A comment (`CommentBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn comment_body(body: &Value) -> Result<Comment, ApiError> {
    with_object(body, parse_comment).map(|kept| Comment {
        body: text(&kept, "body").unwrap_or_default(),
        internal: kept
            .get("internal")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    })
}

fn parse_reply(map: &Map<String, Value>) -> Result<Map<String, Value>, ApiError> {
    let mut kept = Map::new();
    keep(&mut kept, "body", judge("body", map.get("body"), &REPLY)?);
    Ok(kept)
}

/// The fields of a parent's reply that passed (`PortalCommentBody`).
///
/// # Errors
///
/// "Keep the reply under 2,000 characters."
pub fn reply_kept(body: &Value) -> Result<Value, ApiError> {
    with_object(body, parse_reply).map(Value::Object)
}

/// A reply from a parent (`PortalCommentBody`).
///
/// # Errors
///
/// "Keep the reply under 2,000 characters."
pub fn reply_body(body: &Value) -> Result<String, ApiError> {
    with_object(body, parse_reply).map(|kept| text(&kept, "body").unwrap_or_default())
}

fn parse_escalate(map: &Map<String, Value>) -> Result<Map<String, Value>, ApiError> {
    let mut kept = Map::new();
    keep(
        &mut kept,
        "reason",
        judge("reason", map.get("reason"), &REASON)?,
    );
    Ok(kept)
}

/// The fields of an escalation body that passed (`EscalateBody`).
///
/// # Errors
///
/// "Keep the reason under 500 characters."
pub fn escalate_kept(body: &Value) -> Result<Value, ApiError> {
    with_object(body, parse_escalate).map(Value::Object)
}

/// Why a request is escalated (`EscalateBody`).
///
/// # Errors
///
/// "Keep the reason under 500 characters."
pub fn escalate_body(body: &Value) -> Result<String, ApiError> {
    with_object(body, parse_escalate).map(|kept| text(&kept, "reason").unwrap_or_default())
}
