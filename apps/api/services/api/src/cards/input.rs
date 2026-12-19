//! The cards' request bodies and query strings, judged as `cards.dto.ts` declared them.
//! `tests/parity/campus/cards_dto.rs` holds each one to the legacy pipe on seeded input.

use api_contract::ApiError;
use domain_campus::cards::{
    CARD_ACCENTS, CARD_EVENT_KINDS, HOLDER_KINDS, REVOKE_REASONS, ZONE_DEFAULTS,
};
use serde_json::Value;

use crate::{
    canteen::request::form::{
        DATE_SAID, Judge, Kept, List, ListCheck, ListTest, PAGE, check, number, optional, required,
        required_trimmed, trimmed,
    },
    http::{Check, Declared, Params, Test, query_object},
};

const NAME_Q: Declared<'static> =
    optional(&[Check::new(Test::IsString), Check::new(Test::MaxLength(80))]);
const Q: (&str, Judge) = ("q", Judge::Declared(&NAME_Q));
const DAY: Judge = Judge::Date {
    optional: true,
    blank_is_absent: false,
    message: DATE_SAID,
};
const ANY_UUID: Declared<'static> = optional(&[Check::new(Test::Uuid)]);

const HOLDERS_QUERY: [(&str, Judge); 1] = [Q];

const CARD_STATE: Declared<'static> = optional(&[Check::new(Test::IsIn(&[
    "active", "upcoming", "expired", "revoked",
]))]);
const HOLDER_FILTER: Declared<'static> = optional(&[Check::new(Test::IsIn(&HOLDER_KINDS))]);
const CARDS_QUERY: [(&str, Judge); 5] = [
    Q,
    ("state", Judge::Declared(&CARD_STATE)),
    ("holder", Judge::Declared(&HOLDER_FILTER)),
    PAGE[0],
    PAGE[1],
];

const HOLDER_KIND: Declared<'static> = required(&[Check::said(
    Test::IsIn(&HOLDER_KINDS),
    "Say whether the card is for {a person} or for staff.",
)]);
const HOLDER_ID: Declared<'static> =
    required(&[Check::said(Test::Uuid, "Choose who the card is for.")]);
const TEMPLATE_ID: Declared<'static> =
    required(&[Check::said(Test::Uuid, "Choose a card template.")]);
const ZONE_IDS: [ListCheck; 3] = [
    ListCheck::new(ListTest::IsArray),
    ListCheck::new(ListTest::MaxSize(40)),
    ListCheck::said(ListTest::EachUuid, "Choose zones from the list."),
];
const ISSUE: [(&str, Judge); 5] = [
    ("holderKind", Judge::Declared(&HOLDER_KIND)),
    ("holderId", Judge::Declared(&HOLDER_ID)),
    ("templateId", Judge::Declared(&TEMPLATE_ID)),
    (
        "validFrom",
        Judge::Date {
            optional: true,
            blank_is_absent: true,
            message: "Choose the first day of the card.",
        },
    ),
    (
        "zoneIds",
        Judge::List(List {
            optional: true,
            checks: &ZONE_IDS,
            nested: None,
        }),
    ),
];

const REASON: Declared<'static> = required(&[Check::said(
    Test::IsIn(&REVOKE_REASONS),
    "Say why the card is being withdrawn.",
)]);
const NOTE: Declared<'static> = trimmed(&[
    Check::said(Test::MaxLength(200), "Keep the note under 200 characters."),
    Check::new(Test::IsString),
]);
const WITHDRAW: [(&str, Judge); 2] = [
    ("reason", Judge::Declared(&REASON)),
    ("note", Judge::Declared(&NOTE)),
];

const ZONE_ID: Declared<'static> = required(&[Check::said(Test::Uuid, "Choose a zone.")]);
const WEEKDAYS: Declared<'static> = number(
    true,
    &[
        Check::said(Test::Int, "Choose the days of the week."),
        Check::said(Test::Min(1), "Choose at least one day of the week."),
        Check::said(Test::Max(127), "Choose at least one day of the week."),
    ],
);
const ACCESS_ZONE: [(&str, Judge); 6] = [
    ("zoneId", Judge::Declared(&ZONE_ID)),
    (
        "validFrom",
        Judge::Date {
            optional: true,
            blank_is_absent: true,
            message: "Choose a real first day.",
        },
    ),
    (
        "validUntil",
        Judge::Date {
            optional: true,
            blank_is_absent: true,
            message: "Choose a real last day.",
        },
    ),
    ("weekdays", Judge::Declared(&WEEKDAYS)),
    (
        "fromTime",
        Judge::Clock {
            optional: true,
            blank_is_absent: true,
        },
    ),
    (
        "untilTime",
        Judge::Clock {
            optional: true,
            blank_is_absent: true,
        },
    ),
];
const ZONES: [ListCheck; 2] = [
    ListCheck::new(ListTest::MaxSize(40)),
    ListCheck::said(ListTest::IsArray, "List the zones the card opens."),
];
const ACCESS: [(&str, Judge); 1] = [(
    "zones",
    Judge::List(List {
        optional: false,
        checks: &ZONES,
        nested: Some(&ACCESS_ZONE),
    }),
)];

const PRINT_IDS: [ListCheck; 3] = [
    ListCheck::said(ListTest::IsArray, "Choose the cards to print."),
    ListCheck::said(ListTest::MaxSize(24), "Print at most 24 cards at a time."),
    ListCheck::said(ListTest::EachUuid, "Choose cards from the list."),
];
const PRINT: [(&str, Judge); 1] = [(
    "ids",
    Judge::List(List {
        optional: false,
        checks: &PRINT_IDS,
        nested: None,
    }),
)];

const TEMPLATE_NAME: Declared<'static> = required_trimmed(&[
    Check::said(Test::MaxLength(80), "Keep the name under 80 characters."),
    Check::said(Test::NotEmpty, "Give the template a name."),
    Check::said(Test::IsString, "Give the template a name."),
]);
const TEMPLATE_HOLDER: Declared<'static> = required(&[Check::said(
    Test::IsIn(&HOLDER_KINDS),
    "Say whether it is for {person.many} or for staff.",
)]);
const VALID_MONTHS: Declared<'static> = number(
    false,
    &[
        Check::said(Test::Max(60), "A card is good for at most 60 months."),
        Check::said(Test::Min(1), "A card is good for at least a month."),
        Check::said(Test::Int, "Give the months as a whole number."),
    ],
);
const FOOTER: Declared<'static> = trimmed(&[
    Check::said(Test::MaxLength(120), "Keep the line under 120 characters."),
    Check::new(Test::IsString),
]);
const ACCENT: Declared<'static> = required(&[Check::said(
    Test::IsIn(&CARD_ACCENTS),
    "Choose a colour from the list.",
)]);
const TEMPLATE: [(&str, Judge); 5] = [
    ("name", Judge::Declared(&TEMPLATE_NAME)),
    ("holder", Judge::Declared(&TEMPLATE_HOLDER)),
    ("validMonths", Judge::Declared(&VALID_MONTHS)),
    ("footer", Judge::Declared(&FOOTER)),
    ("accent", Judge::Declared(&ACCENT)),
];

const ZONE_NAME: Declared<'static> = required_trimmed(&[
    Check::said(Test::MaxLength(80), "Keep the name under 80 characters."),
    Check::said(Test::NotEmpty, "Give the zone a name."),
    Check::said(Test::IsString, "Give the zone a name."),
]);
const DEFAULT_FOR: Declared<'static> = required(&[Check::said(
    Test::IsIn(&ZONE_DEFAULTS),
    "Say whose cards are given this zone.",
)]);
const ZONE: [(&str, Judge); 3] = [
    ("name", Judge::Declared(&ZONE_NAME)),
    ("defaultFor", Judge::Declared(&DEFAULT_FOR)),
    (
        "open",
        Judge::Boolean {
            optional: false,
            message: Some("Say whether the zone is open to cards."),
        },
    ),
];

const RETIRED: Declared<'static> = optional(&[Check::new(Test::IsIn(&["true", "false"]))]);
const RETIRED_QUERY: [(&str, Judge); 1] = [("retired", Judge::Declared(&RETIRED))];

const EVENT_KIND: Declared<'static> = optional(&[Check::new(Test::IsIn(&CARD_EVENT_KINDS))]);
const LOG_QUERY: [(&str, Judge); 3] = [("kind", Judge::Declared(&EVENT_KIND)), PAGE[0], PAGE[1]];

const CODE: Declared<'static> = required(&[
    Check::said(Test::MaxLength(480), "That is not a card code."),
    Check::said(Test::NotEmpty, "Scan a card."),
    Check::said(Test::IsString, "Scan a card."),
]);
const DOOR: Declared<'static> = required(&[Check::said(Test::Uuid, "Choose the door.")]);
const VERIFY: [(&str, Judge); 2] = [
    ("code", Judge::Declared(&CODE)),
    ("zoneId", Judge::Declared(&DOOR)),
];

const GRANTED: Declared<'static> = optional(&[Check::new(Test::IsIn(&["true", "false"]))]);
const SCANS_QUERY: [(&str, Judge); 5] = [
    ("day", DAY),
    ("granted", Judge::Declared(&GRANTED)),
    ("zoneId", Judge::Declared(&ANY_UUID)),
    PAGE[0],
    PAGE[1],
];

/// `HoldersQueryDto`: the search for someone to make a card for.
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn holders_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &HOLDERS_QUERY)
}

/// `CardsQueryDto`.
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn cards_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &CARDS_QUERY)
}

/// `IssueBody`.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn issue_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &ISSUE)
}

/// `WithdrawBody` (also what a replacement is asked with).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn withdraw_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &WITHDRAW)
}

/// `AccessBody`: the zones a card opens, written out in full.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn access_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &ACCESS)
}

/// `PrintBody`.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn print_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &PRINT)
}

/// `TemplateBody`.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn template_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &TEMPLATE)
}

/// `ZoneBody`.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn zone_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &ZONE)
}

/// `RetiredQueryDto`: whether retired templates and zones are listed too.
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn retired_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &RETIRED_QUERY)
}

/// `LogQueryDto`: the cards' log.
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn log_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &LOG_QUERY)
}

/// `VerifyBody`: what a scanner read, and the door it is at.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn verify_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &VERIFY)
}

/// `ScansQueryDto`.
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn scans_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &SCANS_QUERY)
}

pub(super) use crate::canteen::request::form::real_day;

/// A query string judged by `judge`.
pub(super) fn query(
    params: &Params,
    judge: fn(&Value) -> Result<Kept, ApiError>,
) -> Result<Kept, ApiError> {
    judge(&query_object(params))
}
