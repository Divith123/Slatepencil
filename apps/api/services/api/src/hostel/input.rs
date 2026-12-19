//! The hostel's request bodies and query strings, judged as `hostel.dto.ts` declared them.
//! `tests/parity/campus/hostel_dto.rs` holds each one to the legacy pipe on seeded input.

use api_contract::ApiError;
use domain_campus::hostel::{LEAVE_DECISIONS, LEAVE_STATUSES, ROLL_MARKS};
use serde_json::Value;

use crate::http::pipe::{Check, Kept, Prop, Test, check};

/// `@IsOptional() @Trim() @MaxLength(max) @IsString()`.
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

/// `@IsOptional() @Trim() @MaxLength(max, long) @IsNotEmpty(empty) @IsString()`.
macro_rules! changed {
    ($name:literal, $max:expr, $long:literal, $empty:literal) => {
        Prop::new(
            $name,
            &[
                Check::said(Test::MaxLength($max), $long),
                Check::said(Test::NotEmpty, $empty),
                Check::new(Test::IsString),
            ],
        )
        .optional()
        .trim()
    };
}

/// `@IsUUID("all", { message })`.
macro_rules! uuid {
    ($name:literal, $said:literal) => {
        Prop::new($name, &[Check::said(Test::Uuid, $said)])
    };
}

/// `@IsOptional() @IsUUID("all")`.
macro_rules! any_uuid {
    ($name:literal) => {
        Prop::new($name, &[Check::new(Test::Uuid)]).optional()
    };
}

/// `@IsOptional() @IsBoolean()`.
macro_rules! flag {
    ($name:literal) => {
        Prop::new($name, &[Check::new(Test::Boolean)]).optional()
    };
}

const BUILDING_NAME: Prop = required!(
    "name",
    80,
    "Keep the name under 80 characters.",
    "Give the building a name."
);
const BUILDING_CODE: Prop = required!(
    "code",
    12,
    "Keep the code under 12 characters.",
    "Give the building a short code."
);
static BUILDING: [Prop; 5] = [
    BUILDING_NAME,
    BUILDING_CODE,
    typed!("wardenName", 80),
    typed!("wardenPhone", 40),
    flag!("active"),
];
static BUILDING_CHANGES: [Prop; 5] = [
    BUILDING_NAME.optional(),
    BUILDING_CODE.optional(),
    typed!("wardenName", 80),
    typed!("wardenPhone", 40),
    flag!("active"),
];

const FLOOR: Prop = Prop::new(
    "floor",
    &[
        Check::said(Test::Int, "The floor must be a whole number."),
        Check::new(Test::Min(-5)),
        Check::new(Test::Max(99)),
    ],
)
.optional()
.number();
static ROOM: [Prop; 5] = [
    uuid!("buildingId", "Choose a building."),
    required!(
        "label",
        20,
        "Keep the room under 20 characters.",
        "Give the room a number or name."
    ),
    FLOOR,
    Prop::new(
        "beds",
        &[
            Check::said(Test::Int, "Beds must be a whole number."),
            Check::new(Test::Min(0)),
            Check::said(
                Test::Max(20),
                "A room can be made with at most 20 beds at once.",
            ),
        ],
    )
    .optional()
    .number(),
    flag!("active"),
];
static ROOM_CHANGES: [Prop; 3] = [
    changed!(
        "label",
        20,
        "Keep the room under 20 characters.",
        "Give the room a number or name."
    ),
    FLOOR,
    flag!("active"),
];

static BED: [Prop; 2] = [
    uuid!("roomId", "Choose a room."),
    required!(
        "label",
        20,
        "Keep the bed under 20 characters.",
        "Give the bed a number or name."
    ),
];
static BED_CHANGES: [Prop; 2] = [
    changed!(
        "label",
        20,
        "Keep the bed under 20 characters.",
        "Give the bed a number or name."
    ),
    flag!("active"),
];

const PAGE: [Prop; 2] = [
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

const SEARCH: Prop = Prop::new(
    "q",
    &[Check::new(Test::MaxLength(80)), Check::new(Test::IsString)],
)
.optional();

static STAYS_QUERY: [Prop; 6] = [
    any_uuid!("buildingId"),
    any_uuid!("studentId"),
    SEARCH,
    Prop::new("show", &[Check::new(Test::IsIn(&["current", "all"]))]).optional(),
    PAGE[0],
    PAGE[1],
];
static CANDIDATES_QUERY: [Prop; 1] = [SEARCH];
static CHECK_IN: [Prop; 3] = [
    uuid!("studentId", "Choose {a person}."),
    uuid!("bedId", "Choose a bed."),
    Prop::new("startedOn", &[Check::new(Test::IsoDate)])
        .optional()
        .blank_absent(),
];
static MOVE: [Prop; 1] = [uuid!("bedId", "Choose the bed they are moving to.")];
static CHECK_OUT: [Prop; 1] = [Prop::new("endedOn", &[Check::new(Test::IsoDate)])
    .optional()
    .blank_absent()];
static ROLL_CALL_QUERY: [Prop; 1] = [any_uuid!("buildingId")];
static ROLL_MARK: [Prop; 3] = [
    uuid!("studentId", "Choose a resident."),
    Prop::new(
        "status",
        &[Check::said(
            Test::IsIn(&ROLL_MARKS),
            "Mark them present or absent.",
        )],
    ),
    typed!("note", 300, "Keep the note under 300 characters."),
];
static LEAVES_QUERY: [Prop; 4] = [
    Prop::new("status", &[Check::new(Test::IsIn(&LEAVE_STATUSES))]).optional(),
    any_uuid!("studentId"),
    PAGE[0],
    PAGE[1],
];
static LEAVE: [Prop; 5] = [
    uuid!("studentId", "Choose a resident."),
    Prop::new(
        "leavesOn",
        &[Check::said(Test::IsoDate, "Choose the day they leave.")],
    ),
    Prop::new(
        "returnsOn",
        &[Check::said(Test::IsoDate, "Choose the day they are back.")],
    ),
    typed!("reason", 300, "Keep the reason under 300 characters."),
    typed!("collectedBy", 120, "Keep this under 120 characters."),
];
static LEAVE_DECISION: [Prop; 2] = [
    Prop::new(
        "decision",
        &[Check::said(
            Test::IsIn(&LEAVE_DECISIONS),
            "Approve it or turn it down.",
        )],
    ),
    typed!("note", 300, "Keep the note under 300 characters."),
];
static ID: [Prop; 1] = [uuid!("id", "That is not a valid id.")];

macro_rules! judge {
    ($($(#[$doc:meta])* $name:ident => $rules:ident;)*) => {
        $(
            $(#[$doc])*
            pub(super) fn $name(body: &Value) -> Result<Kept, ApiError> {
                check(body, &$rules)
            }
        )*

        /// Judges `body` as the named DTO and returns what the pipe kept as JSON. For the parity
        /// test.
        ///
        /// # Errors
        ///
        /// The sentence of the first field that is wrong.
        pub fn judged(dto: &str, body: &Value) -> Result<Value, ApiError> {
            match dto {
                $(stringify!($name) => $name(body),)*
                _ => check(body, &ID),
            }
            .map(Kept::into_value)
        }
    };
}

judge! {
    /// A building (`BuildingBody`).
    building_body => BUILDING;
    /// A change to a building (`BuildingChanges`).
    building_changes => BUILDING_CHANGES;
    /// A room (`RoomBody`).
    room_body => ROOM;
    /// A change to a room (`RoomChanges`).
    room_changes => ROOM_CHANGES;
    /// A bed (`BedBody`).
    bed_body => BED;
    /// A change to a bed (`BedChanges`).
    bed_changes => BED_CHANGES;
    /// The stays list's query string (`StaysQueryDto`).
    stays_query => STAYS_QUERY;
    /// The candidates search's query string (`CandidatesQueryDto`).
    candidates_query => CANDIDATES_QUERY;
    /// Giving a resident a bed (`CheckInBody`).
    check_in_body => CHECK_IN;
    /// Moving a resident to another bed (`MoveBody`).
    move_body => MOVE;
    /// A resident leaving the hostel (`CheckOutBody`).
    check_out_body => CHECK_OUT;
    /// The roll's query string (`RollCallQueryDto`).
    roll_call_query => ROLL_CALL_QUERY;
    /// A resident present or absent tonight (`RollMarkBody`).
    roll_mark_body => ROLL_MARK;
    /// The leaves list's query string (`LeavesQueryDto`).
    leaves_query => LEAVES_QUERY;
    /// A leave being asked for (`LeaveBody`).
    leave_body => LEAVE;
    /// Approving or turning down a leave (`LeaveDecisionBody`).
    leave_decision_body => LEAVE_DECISION;
}

/// One id, named in the body (`IdDto`).
pub(super) fn id_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &ID)
}
