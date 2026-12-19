//! The onboarding request bodies and query strings, judged as `onboarding.dto.ts` declared them.

use api_contract::ApiError;
use serde_json::Value;

use crate::http::pipe::{Check, Kept, Prop, Test, check, text};

const OBJECT: &[Check] = &[Check::new(Test::Object)];

const fn section(name: &'static str) -> Prop {
    Prop::new(name, OBJECT).optional()
}

static WORKSPACE: [Prop; 6] = [
    section("identity"),
    section("location"),
    section("people"),
    section("configuration"),
    section("branding"),
    section("plan"),
];

static AVAILABILITY: [Prop; 2] = [text!("value", 63), text!("new", 10)];

static DISCARD: [Prop; 1] = [Prop::new(
    "confirm",
    &[
        Check::said(
            Test::IsString,
            "Type the institution's name exactly to delete it.",
        ),
        Check::new(Test::MaxLength(200)),
    ],
)
.optional()];

static SETUP: [Prop; 1] = [Prop::new(
    "source",
    &[Check::said(
        Test::IsIn(&["import", "migration", "scratch"]),
        "Unknown setup path.",
    )],
)];

/// Everything the wizard collected (`WorkspaceBody`).
///
/// # Errors
///
/// The sentence of the first section that is not an object.
pub(super) fn workspace_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &WORKSPACE)
}

/// Whether a workspace address is still free (`AvailabilityQueryDto`).
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub(super) fn availability_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &AVAILABILITY)
}

/// The name typed to confirm a deletion (`DiscardBody`).
///
/// # Errors
///
/// The sentence of the field that is wrong.
pub(super) fn discard_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &DISCARD)
}

/// The path the owner is setting the institution up on (`SetupPathBody`).
///
/// # Errors
///
/// "Unknown setup path."
pub(super) fn setup_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &SETUP)
}

/// The kept fields of one of the onboarding request bodies or query strings, named as the DTOs
/// are, for the parity test against the legacy pipe.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn judged(dto: &str, body: &Value) -> Result<Value, ApiError> {
    match dto {
        "workspace" => workspace_body(body),
        "availability" => availability_query(body),
        "discard" => discard_body(body),
        _ => setup_body(body),
    }
    .map(Kept::into_value)
}
