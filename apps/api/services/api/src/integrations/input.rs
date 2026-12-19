//! The bodies and query strings of the integrations routes, judged as `integrations.dto.ts`
//! declared them. `tests/parity/platform/platform_dto.rs` holds each one to the legacy pipe on seeded input.

use api_contract::ApiError;
use serde_json::{Map, Value};

use super::fields::{self, Each, Fields};
use crate::http::{Check, Declared, Test};

/// `@IsOptional() [@Trim()] @IsString() @MaxLength(max)`.
macro_rules! text {
    ($max:literal, $trim:literal) => {
        Declared {
            optional: true,
            trim: $trim,
            number: false,
            checks: &[
                Check::new(Test::IsString),
                Check::new(Test::MaxLength($max)),
            ],
        }
    };
}

const NAME: Declared<'static> = text!(160, true);
const DESCRIPTION: Declared<'static> = text!(600, true);
const URL: Declared<'static> = text!(1000, true);
const DAY: Declared<'static> = text!(10, false);
const OWNER: Declared<'static> = text!(80, false);

fn scopes(name: &str, raw: Option<&Value>) -> Result<Option<Value>, ApiError> {
    fields::array(name, raw, 20, Each::Text)
}

const CLIENT: Fields<'static> = &[
    ("name", |n, r| fields::declared(n, r, &NAME)),
    ("description", |n, r| fields::declared(n, r, &DESCRIPTION)),
    ("scopes", scopes),
    ("expiresOn", |n, r| fields::declared(n, r, &DAY)),
    ("ownerId", |n, r| fields::declared(n, r, &OWNER)),
];
const ROTATE: Fields<'static> = &[("expiresOn", |n, r| fields::declared(n, r, &DAY))];
const WEBHOOK: Fields<'static> = &[
    ("name", |n, r| fields::declared(n, r, &NAME)),
    ("url", |n, r| fields::declared(n, r, &URL)),
    ("events", scopes),
    ("ownerId", |n, r| fields::declared(n, r, &OWNER)),
];

const STATUS: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: false,
    checks: &[Check::said(
        Test::IsIn(&["pending", "delivered", "failed"]),
        "Choose pending, delivered or failed.",
    )],
};
const DELIVERY_LIMIT: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: true,
    checks: &[
        Check::new(Test::Int),
        Check::new(Test::Min(1)),
        Check::new(Test::Max(100)),
    ],
};
const DELIVERY_OFFSET: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: true,
    checks: &[Check::new(Test::Int), Check::new(Test::Min(0))],
};
const DELIVERIES: Fields<'static> = &[
    ("status", |n, r| fields::declared(n, r, &STATUS)),
    ("limit", |n, r| fields::declared(n, r, &DELIVERY_LIMIT)),
    ("offset", |n, r| fields::declared(n, r, &DELIVERY_OFFSET)),
];

const ROSTER_LIMIT: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: true,
    checks: &[
        Check::said(Test::Int, "limit must be a whole number."),
        Check::said(Test::Min(1), "limit must be at least 1."),
    ],
};
const ROSTER_OFFSET: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: true,
    checks: &[
        Check::said(Test::Int, "offset must be a whole number."),
        Check::said(Test::Min(0), "offset cannot be negative."),
    ],
};
const FILTER: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: false,
    checks: &[
        Check::new(Test::IsString),
        Check::said(Test::MaxLength(300), "That filter is too long."),
    ],
};
const ROSTER: Fields<'static> = &[
    ("limit", |n, r| fields::declared(n, r, &ROSTER_LIMIT)),
    ("offset", |n, r| fields::declared(n, r, &ROSTER_OFFSET)),
    ("filter", |n, r| fields::declared(n, r, &FILTER)),
];

/// What a key body said (`ClientBody`), with only the fields that were sent.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn client_body(body: &Value) -> Result<Map<String, Value>, ApiError> {
    fields::run(body, CLIENT)
}

/// What a rotation said (`RotateKeyBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn rotate_body(body: &Value) -> Result<Map<String, Value>, ApiError> {
    fields::run(body, ROTATE)
}

/// What a webhook body said (`WebhookBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn webhook_body(body: &Value) -> Result<Map<String, Value>, ApiError> {
    fields::run(body, WEBHOOK)
}

/// The delivery list's query string (`DeliveryQueryDto`), as an object.
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn deliveries_query(query: &Value) -> Result<Map<String, Value>, ApiError> {
    fields::run(query, DELIVERIES)
}

/// The roster's query string (`RosterQueryDto`), as an object.
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn roster_query(query: &Value) -> Result<Map<String, Value>, ApiError> {
    fields::run(query, ROSTER)
}
