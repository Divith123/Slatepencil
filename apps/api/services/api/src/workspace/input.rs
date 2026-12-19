//! The members and invitations request bodies, judged as `workspace.dto.ts` declared them.
//! `tests/parity/people/workspace_dto.rs` holds each one to the legacy pipe on seeded input.

use api_contract::ApiError;
use serde_json::Value;

use crate::http::pipe::{Check, Kept, Prop, Test, check, text};

static ROLE: [Prop; 1] = [Prop::new(
    "role",
    &[
        Check::said(Test::IsString, "Choose a role from the list."),
        Check::new(Test::MaxLength(40)),
    ],
)];

static INVITE: [Prop; 2] = [
    Prop::new(
        "emails",
        &[
            Check::said(Test::Array, "Enter at least one email address."),
            Check::new(Test::ArrayMax(20)),
            Check::said(Test::EachString, "Enter at least one email address."),
            Check::new(Test::EachMaxLength(320)),
        ],
    ),
    text!("role", 40),
];

static ACCEPT: [Prop; 2] = [
    Prop::new(
        "name",
        &[
            Check::said(Test::IsString, "Enter your name."),
            Check::new(Test::MaxLength(80)),
        ],
    )
    .optional(),
    text!("password", 128),
];

/// The role to give a member (`RoleBody`).
///
/// # Errors
///
/// The sentence of the field that is wrong.
pub(super) fn role_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &ROLE)
}

/// Addresses to invite and the role they join in (`InviteBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(super) fn invite_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &INVITE)
}

/// A new person's details when they accept an invitation (`AcceptBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(super) fn accept_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &ACCEPT)
}

/// The kept fields of one of the workspace request bodies, named as the DTOs are, for the parity
/// test against the legacy pipe.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn judged(dto: &str, body: &Value) -> Result<Value, ApiError> {
    match dto {
        "role" => role_body(body),
        "invite" => invite_body(body),
        _ => accept_body(body),
    }
    .map(Kept::into_value)
}
