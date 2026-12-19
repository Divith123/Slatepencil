//! Transport's request bodies and query strings, judged as `transport.dto.ts` declared them.
//! `tests/parity/campus/transport_dto.rs` holds each one to the legacy pipe on seeded input.

use api_contract::ApiError;
use domain_campus::transport::{RIDER_STATUSES, TRIP_DIRECTIONS};
use serde_json::Value;

use crate::http::pipe::{Check, Kept, Prop, Test, check};

/// `@IsString(empty) @Trim() @IsNotEmpty(empty) @MaxLength(max, long)`.
macro_rules! required {
    ($name:literal, $max:expr, $long:literal, $empty:literal) => {
        Prop::new(
            $name,
            &[
                Check::said(Test::IsString, $empty),
                Check::said(Test::NotEmpty, $empty),
                Check::said(Test::MaxLength($max), $long),
            ],
        )
        .trim()
    };
}

/// `@IsOptional() @IsString() @Trim() @MaxLength(max)`.
macro_rules! typed {
    ($name:literal, $max:expr) => {
        Prop::new(
            $name,
            &[
                Check::new(Test::IsString),
                Check::new(Test::MaxLength($max)),
            ],
        )
        .optional()
        .trim()
    };
}

const VEHICLE_NAME: Prop = required!(
    "name",
    80,
    "Keep the name under 80 characters.",
    "Give the vehicle a name."
);
const REGISTRATION: Prop = required!(
    "registrationNumber",
    20,
    "Keep the registration under 20 characters.",
    "Give the registration number."
);
const CAPACITY: Prop = Prop::new(
    "capacity",
    &[
        Check::said(Test::Int, "Seats must be a whole number."),
        Check::said(Test::Min(1), "A vehicle needs at least one seat."),
        Check::said(Test::Max(999), "A vehicle can have at most 999 seats."),
    ],
)
.optional()
.number();
const ACCESSIBLE: Prop = Prop::new("accessible", &[Check::new(Test::Boolean)]).optional();
const ACTIVE: Prop = Prop::new("active", &[Check::new(Test::Boolean)]).optional();

static VEHICLE: [Prop; 8] = [
    VEHICLE_NAME,
    REGISTRATION,
    CAPACITY,
    typed!("driverName", 80),
    typed!("driverPhone", 40),
    typed!("attendantName", 80),
    ACCESSIBLE,
    ACTIVE,
];
static VEHICLE_CHANGES: [Prop; 8] = [
    VEHICLE_NAME.optional(),
    REGISTRATION.optional(),
    CAPACITY,
    typed!("driverName", 80),
    typed!("driverPhone", 40),
    typed!("attendantName", 80),
    ACCESSIBLE,
    ACTIVE,
];

static STOP: [Prop; 4] = [
    Prop::new("id", &[Check::new(Test::Uuid)])
        .optional()
        .blank_absent(),
    typed!("name", 80),
    Prop::new("pickupTime", &[Check::new(Test::ClockTime)])
        .optional()
        .blank_absent(),
    Prop::new("dropTime", &[Check::new(Test::ClockTime)])
        .optional()
        .blank_absent(),
];

const ROUTE_NAME: Prop = required!(
    "name",
    120,
    "Keep the name under 120 characters.",
    "Give the route a name."
);
const ROUTE_CODE: Prop = required!(
    "code",
    12,
    "Keep the code under 12 characters.",
    "Give the route a short code."
);
const VEHICLE_ID: Prop = Prop::new(
    "vehicleId",
    &[Check::said(Test::Uuid, "Choose a vehicle from the fleet.")],
)
.optional()
.blank_absent();
const MONTHLY_FEE: Prop = Prop::new(
    "monthlyFee",
    &[
        Check::said(
            Test::Int,
            "The fee must be a whole number of the smallest unit.",
        ),
        Check::said(Test::Min(0), "The fee cannot be negative."),
        Check::new(Test::Max(100_000_000)),
    ],
)
.optional()
.number();
const STOPS: Prop = Prop::new(
    "stops",
    &[
        Check::new(Test::Array),
        Check::said(Test::ArrayMax(40), "A route can have at most 40 stops."),
    ],
)
.optional()
.nested(&STOP);

static ROUTE: [Prop; 6] = [
    ROUTE_NAME,
    ROUTE_CODE,
    VEHICLE_ID,
    MONTHLY_FEE,
    ACTIVE,
    STOPS,
];
static ROUTE_CHANGES: [Prop; 6] = [
    ROUTE_NAME.optional(),
    ROUTE_CODE.optional(),
    VEHICLE_ID,
    MONTHLY_FEE,
    ACTIVE,
    STOPS,
];

static ALLOCATIONS_QUERY: [Prop; 4] = [
    Prop::new("routeId", &[Check::new(Test::Uuid)]).optional(),
    Prop::new("studentId", &[Check::new(Test::Uuid)]).optional(),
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
static ATTACH: [Prop; 3] = [
    Prop::new("routeId", &[Check::said(Test::Uuid, "Choose a route.")]),
    Prop::new(
        "studentId",
        &[Check::said(Test::Uuid, "Choose {a person}.")],
    ),
    Prop::new(
        "stopId",
        &[Check::said(
            Test::Uuid,
            "Choose one of the stops of this route.",
        )],
    )
    .optional()
    .blank_absent(),
];
static ROSTER_QUERY: [Prop; 1] =
    [Prop::new("direction", &[Check::new(Test::IsIn(&TRIP_DIRECTIONS))]).optional()];
static BOARDING: [Prop; 3] = [
    Prop::new("studentId", &[Check::said(Test::Uuid, "Choose a rider.")]),
    Prop::new("direction", &[Check::new(Test::IsIn(&TRIP_DIRECTIONS))]).optional(),
    Prop::new(
        "status",
        &[Check::said(
            Test::IsIn(&RIDER_STATUSES),
            "Mark them boarded, off or absent.",
        )],
    ),
];
static ID: [Prop; 1] = [Prop::new(
    "id",
    &[Check::said(Test::Uuid, "That is not a valid id.")],
)];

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
    /// A vehicle (`VehicleBody`).
    vehicle_body => VEHICLE;
    /// A change to a vehicle (`VehicleChanges`).
    vehicle_changes => VEHICLE_CHANGES;
    /// A route with its stops (`RouteBody`).
    route_body => ROUTE;
    /// A change to a route (`RouteChanges`).
    route_changes => ROUTE_CHANGES;
    /// The seats list's query string (`AllocationsQueryDto`).
    allocations_query => ALLOCATIONS_QUERY;
    /// A student taking a seat (`AttachBody`).
    attach_body => ATTACH;
    /// The roster's query string (`RosterQueryDto`).
    roster_query => ROSTER_QUERY;
    /// A rider boarding, getting off or staying home (`BoardingBody`).
    boarding_body => BOARDING;
}

/// One id, named in the body (`IdDto`).
pub(super) fn id_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &ID)
}
