//! The gate's request bodies and query strings, judged as `gate.dto.ts` declared them.
//! `tests/parity/campus/gate_dto.rs` holds each one to the legacy pipe on seeded input.

use api_contract::ApiError;
use domain_campus::gate::{GATE_EVENT_KINDS, HOLD_RESOLUTIONS};
use serde_json::Value;

use super::custody::permission_input::{self, PAGE};
use crate::http::pipe::{Check, Kept, Prop, Test, check};

/// `@IsOptional() @Trim() @MaxLength(max) @IsString()`, with the sentence the DTO gave the length
/// when it gave one.
macro_rules! typed {
    ($name:literal, $max:expr) => {
        Prop::new(
            $name,
            &[
                Check::new(Test::MaxLength($max)),
                Check::new(Test::IsString),
            ],
        )
        .optional()
        .trim()
    };
    ($name:literal, $max:expr, $said:literal) => {
        Prop::new(
            $name,
            &[
                Check::said(Test::MaxLength($max), $said),
                Check::new(Test::IsString),
            ],
        )
        .optional()
        .trim()
    };
}
pub(super) use typed;

/// `@Trim() @MaxLength(max, long) @IsNotEmpty(empty) @IsString(empty)`.
macro_rules! required {
    ($name:literal, $max:expr, $long:literal, $empty:literal) => {
        Prop::new(
            $name,
            &[
                Check::said(Test::MaxLength($max), $long),
                Check::said(Test::NotEmpty, $empty),
                Check::said(Test::IsString, $empty),
            ],
        )
        .trim()
    };
}

const VISITOR_NAME: Prop = required!(
    "visitorName",
    80,
    "Keep the name under 80 characters.",
    "Give the visitor's name."
);
const PURPOSE: Prop = required!(
    "purpose",
    200,
    "Keep the purpose under 200 characters.",
    "Say what the visit is for."
);

static WALK_IN: [Prop; 8] = [
    VISITOR_NAME,
    typed!("visitorPhone", 40),
    typed!("organisation", 120),
    PURPOSE,
    typed!("hostName", 80),
    typed!("badgeNo", 12, "Keep the badge number under 12 characters."),
    typed!("idSeen", 60, "Keep this under 60 characters."),
    typed!("notes", 300),
];

static ARRIVE: [Prop; 3] = [
    Prop::new(
        "pass",
        &[
            Check::said(Test::MaxLength(40), "That is not a pass."),
            Check::said(Test::NotEmpty, "Enter the pass."),
            Check::said(Test::IsString, "Enter the pass."),
        ],
    ),
    typed!("badgeNo", 12, "Keep the badge number under 12 characters."),
    typed!("idSeen", 60),
];

static SIGN_OUT: [Prop; 1] = [typed!("notes", 300)];

const SEARCH: Prop = Prop::new(
    "q",
    &[Check::new(Test::MaxLength(80)), Check::new(Test::IsString)],
)
.optional();

static VISITS_QUERY: [Prop; 4] = [
    SEARCH,
    Prop::new("show", &[Check::new(Test::IsIn(&["inside", "all"]))]).optional(),
    PAGE[0],
    PAGE[1],
];

static APPOINTMENTS_QUERY: [Prop; 1] = [Prop::new("day", &[Check::new(Test::IsoDate)])
    .optional()
    .blank_absent()];

static APPOINTMENT: [Prop; 8] = [
    VISITOR_NAME,
    typed!("visitorPhone", 40),
    typed!("organisation", 120),
    PURPOSE,
    typed!("hostName", 80),
    Prop::new(
        "expectedOn",
        &[Check::said(Test::IsoDate, "Choose the day of the visit.")],
    ),
    Prop::new("expectedFrom", &[Check::new(Test::ClockTime)])
        .optional()
        .blank_absent(),
    Prop::new("expectedUntil", &[Check::new(Test::ClockTime)])
        .optional()
        .blank_absent(),
];

static LOOKUP: [Prop; 1] = [Prop::new(
    "q",
    &[
        Check::new(Test::MaxLength(80)),
        Check::said(Test::IsString, "Type a name or number."),
    ],
)];

static RELEASE: [Prop; 6] = [
    Prop::new(
        "studentId",
        &[Check::said(Test::Uuid, "Choose {a person}.")],
    ),
    Prop::new(
        "grantId",
        &[Check::said(
            Test::Uuid,
            "Choose who is collecting from the list.",
        )],
    )
    .optional()
    .blank_absent(),
    typed!("name", 80, "Keep the name under 80 characters."),
    typed!("relation", 40),
    Prop::new(
        "idChecked",
        &[Check::said(
            Test::Boolean,
            "Say whether you checked who they are.",
        )],
    ),
    typed!("idNote", 60),
];

static RESOLVE: [Prop; 2] = [
    Prop::new(
        "resolution",
        &[Check::said(
            Test::IsIn(&HOLD_RESOLUTIONS),
            "Release them or refuse.",
        )],
    ),
    permission_input::NOTE_REQUIRED,
];

static LOG_QUERY: [Prop; 3] = [
    Prop::new("kind", &[Check::new(Test::IsIn(&GATE_EVENT_KINDS))]).optional(),
    PAGE[0],
    PAGE[1],
];

/// A visitor arriving without an appointment (`WalkInBody`).
pub(super) fn walk_in_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &WALK_IN)
}

/// A visitor arriving with a pass (`ArriveBody`).
pub(super) fn arrive_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &ARRIVE)
}

/// A visitor going out (`SignOutBody`).
pub(super) fn sign_out_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &SIGN_OUT)
}

/// The visits list's query string (`VisitsQueryDto`).
pub(super) fn visits_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &VISITS_QUERY)
}

/// The appointments list's query string (`AppointmentsQueryDto`).
pub(super) fn appointments_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &APPOINTMENTS_QUERY)
}

/// A visit being planned (`AppointmentBody`).
pub(super) fn appointment_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &APPOINTMENT)
}

/// The child lookup's query string (`LookupQueryDto`).
pub(super) fn lookup_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &LOOKUP)
}

/// Handing a child over (`ReleaseBody`).
pub(super) fn release_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &RELEASE)
}

/// A supervisor deciding a hold (`ResolveBody`).
pub(super) fn resolve_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &RESOLVE)
}

/// The log's query string (`LogQueryDto`).
pub(super) fn log_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &LOG_QUERY)
}

/// Judges `body` as the named DTO and returns what the pipe kept as JSON. For the parity test.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn judged(dto: &str, body: &Value) -> Result<Value, ApiError> {
    match dto {
        "walkIn" => walk_in_body(body),
        "arrive" => arrive_body(body),
        "signOut" => sign_out_body(body),
        "visits" => visits_query(body),
        "appointments" => appointments_query(body),
        "appointment" => appointment_body(body),
        "lookup" => lookup_query(body),
        "release" => release_body(body),
        "resolve" => resolve_body(body),
        "log" => log_query(body),
        other => return permission_input::judged(other, body),
    }
    .map(Kept::into_value)
}
