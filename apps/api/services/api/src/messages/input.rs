//! The message request bodies and query strings, judged as `messages.dto.ts` declared them.
//! `tests/parity/comms/messages_dto.rs` holds each one to the legacy pipe on seeded input.

use api_contract::ApiError;
use serde_json::Value;

use crate::http::{
    Params,
    pipe::{Check, Kept, Prop, Test, check},
    query_object,
};

const BODY_SAID: &str = "Write the message.";
const SUBJECT_SAID: &str = "Give the conversation a topic.";

const BODY: Prop = Prop::new(
    "body",
    &[
        Check::said(Test::IsString, BODY_SAID),
        Check::new(Test::MaxLength(10_000)),
    ],
)
.trim();
const SUBJECT: Prop = Prop::new(
    "subject",
    &[
        Check::said(Test::IsString, SUBJECT_SAID),
        Check::new(Test::MaxLength(240)),
    ],
)
.trim();
const URGENT: Prop = Prop::new("urgent", &[Check::new(Test::Boolean)]).optional();
const ASKS: Prop = Prop::new("needsAcknowledgement", &[Check::new(Test::Boolean)]).optional();

static REPLY: [Prop; 3] = [BODY, URGENT, ASKS];
static START: [Prop; 5] = [
    Prop::new(
        "studentId",
        &[Check::said(Test::Uuid, "Choose {a person}.")],
    ),
    SUBJECT,
    BODY,
    URGENT,
    ASKS,
];
static PORTAL_REPLY: [Prop; 1] = [BODY];
static PORTAL_START: [Prop; 3] = [
    Prop::new("childId", &[Check::said(Test::Uuid, "Choose your child.")]),
    SUBJECT,
    BODY,
];
static PARTICIPANTS: [Prop; 1] = [Prop::new(
    "memberIds",
    &[
        Check::new(Test::Array),
        Check::new(Test::ArrayMax(40)),
        Check::new(Test::EachString),
        Check::new(Test::EachMaxLength(80)),
    ],
)];

const LIMIT: Prop = Prop::new(
    "limit",
    &[
        Check::said(Test::Int, "The page size must be a whole number."),
        Check::new(Test::Min(1)),
        Check::new(Test::Max(200)),
    ],
)
.optional()
.number();
const OFFSET: Prop = Prop::new(
    "offset",
    &[
        Check::said(Test::Int, "The offset must be a whole number."),
        Check::new(Test::Min(0)),
    ],
)
.optional()
.number();

static LIST: [Prop; 6] = [
    Prop::new(
        "scope",
        &[Check::new(Test::IsIn(&["mine", "unassigned", "all"]))],
    )
    .optional()
    .blank_absent(),
    Prop::new("status", &[Check::new(Test::IsIn(&["open", "closed"]))])
        .optional()
        .blank_absent(),
    Prop::new("unread", &[Check::new(Test::IsIn(&["1"]))])
        .optional()
        .blank_absent(),
    Prop::new(
        "q",
        &[Check::new(Test::IsString), Check::new(Test::MaxLength(80))],
    )
    .optional()
    .blank_absent()
    .trim(),
    LIMIT,
    OFFSET,
];

/// A reply from staff (`ReplyBody`).
pub(super) fn reply_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &REPLY)
}

/// A conversation started by staff (`StartBody`).
pub(super) fn start_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &START)
}

/// A reply from a parent (`PortalReplyBody`).
pub(super) fn portal_reply_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &PORTAL_REPLY)
}

/// A conversation started by a parent (`PortalStartBody`).
pub(super) fn portal_start_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &PORTAL_START)
}

/// Who holds a conversation (`ParticipantsBody`).
pub(super) fn participants_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &PARTICIPANTS)
}

/// The conversations list's query string (`ConversationQueryDto`).
pub(super) fn list_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &LIST)
}

/// The query string of `params`, judged.
pub(super) fn query(params: &Params) -> Result<Kept, ApiError> {
    list_query(&query_object(params))
}

/// Judges the named DTO; for the parity test.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn judged(dto: &str, body: &Value) -> Result<Value, ApiError> {
    match dto {
        "reply" => reply_body(body),
        "start" => start_body(body),
        "portalReply" => portal_reply_body(body),
        "portalStart" => portal_start_body(body),
        "participants" => participants_body(body),
        _ => list_query(body),
    }
    .map(Kept::into_value)
}
