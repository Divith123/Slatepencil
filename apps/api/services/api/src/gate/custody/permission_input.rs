//! The pickups' request bodies and query strings, judged as `gate.dto.ts` declared them.

use api_contract::ApiError;
use domain_campus::gate::PICKUP_EFFECTS;
use serde_json::Value;

use crate::gate::input::typed;
use crate::http::pipe::{Check, Kept, Prop, Test, check};

/// `limit` and `offset` as `PageQueryDto` declared them.
pub(in crate::gate) static PAGE: [Prop; 2] = [
    Prop::new(
        "limit",
        &[
            Check::said(Test::Int, "The page size must be a whole number."),
            Check::new(Test::Min(1)),
            Check::new(Test::Max(200)),
        ],
    )
    .optional()
    .number(),
    Prop::new(
        "offset",
        &[
            Check::said(Test::Int, "The offset must be a whole number."),
            Check::new(Test::Min(0)),
        ],
    )
    .optional()
    .number(),
];

/// `@Trim() @MaxLength(300) @IsNotEmpty @IsString`: the reason a hold is decided or a permission
/// withdrawn.
pub(in crate::gate) const NOTE_REQUIRED: Prop = Prop::new(
    "note",
    &[
        Check::said(Test::MaxLength(300), "Keep the note under 300 characters."),
        Check::said(Test::NotEmpty, "Say why, so the record shows the reason."),
        Check::said(Test::IsString, "Say why, so the record shows the reason."),
    ],
)
.trim();

const SEARCH: Prop = Prop::new(
    "q",
    &[Check::new(Test::MaxLength(80)), Check::new(Test::IsString)],
)
.optional();

static PERMISSIONS_QUERY: [Prop; 5] = [
    Prop::new("studentId", &[Check::new(Test::Uuid)]).optional(),
    SEARCH,
    Prop::new("show", &[Check::new(Test::IsIn(&["current", "all"]))]).optional(),
    PAGE[0],
    PAGE[1],
];

static PERMISSION: [Prop; 13] = [
    Prop::new(
        "studentId",
        &[Check::said(Test::Uuid, "Choose {a person}.")],
    ),
    Prop::new(
        "effect",
        &[Check::said(
            Test::IsIn(&PICKUP_EFFECTS),
            "Say whether this person may collect them or is barred.",
        )],
    ),
    Prop::new(
        "guardianId",
        &[Check::said(
            Test::Uuid,
            "Choose one of their {guardian.many}.",
        )],
    )
    .optional()
    .blank_absent(),
    typed!("personName", 80, "Keep the name under 80 characters."),
    typed!("relation", 40),
    typed!("phone", 40),
    typed!("idHint", 120, "Keep this under 120 characters."),
    typed!("note", 300),
    Prop::new(
        "validFrom",
        &[Check::said(Test::IsoDate, "Choose a real first day.")],
    )
    .optional()
    .blank_absent(),
    Prop::new(
        "validUntil",
        &[Check::said(Test::IsoDate, "Choose a real last day.")],
    )
    .optional()
    .blank_absent(),
    Prop::new(
        "weekdays",
        &[
            Check::said(Test::Int, "Choose the days of the week."),
            Check::said(Test::Min(1), "Choose at least one day of the week."),
            Check::said(Test::Max(127), "Choose at least one day of the week."),
        ],
    )
    .optional()
    .number(),
    Prop::new("fromTime", &[Check::new(Test::ClockTime)])
        .optional()
        .blank_absent(),
    Prop::new("untilTime", &[Check::new(Test::ClockTime)])
        .optional()
        .blank_absent(),
];

static REVOKE: [Prop; 1] = [NOTE_REQUIRED];

static CHILDREN_QUERY: [Prop; 1] = [SEARCH];

static CHILD: [Prop; 1] = [Prop::new(
    "studentId",
    &[Check::said(Test::Uuid, "Choose {a person}.")],
)];

/// The permissions list's query string (`PermissionsQueryDto`).
pub(in crate::gate) fn permissions_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &PERMISSIONS_QUERY)
}

/// Who may, or may not, collect a child, and when (`PermissionBody`).
pub(in crate::gate) fn permission_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &PERMISSION)
}

/// The reason a permission is withdrawn (`RevokeBody`).
pub(in crate::gate) fn revoke_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &REVOKE)
}

/// The children search's query string (`ChildrenQueryDto`).
pub(in crate::gate) fn children_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &CHILDREN_QUERY)
}

/// A child whose guardians are authorised (`ChildBody`).
pub(in crate::gate) fn child_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &CHILD)
}

/// Judges `body` as the named pickups DTO and returns what the pipe kept as JSON.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(in crate::gate) fn judged(dto: &str, body: &Value) -> Result<Value, ApiError> {
    match dto {
        "permissions" => permissions_query(body),
        "permission" => permission_body(body),
        "revoke" => revoke_body(body),
        "children" => children_query(body),
        _ => child_body(body),
    }
    .map(Kept::into_value)
}
