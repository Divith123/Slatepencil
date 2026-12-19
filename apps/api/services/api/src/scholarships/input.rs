//! The scholarship routes' request bodies and query strings, judged as `scholarships.dto.ts`
//! declared them. `tests/parity/finance/scholarships_dto.rs` holds each one to the legacy pipe on seeded
//! input.

use api_contract::ApiError;
use domain_finance::scholarships::limits;
use serde_json::Value;

use crate::{
    fees::{
        Kept,
        request::kit::{Spec, check_all},
    },
    http::{Check, Declared, LIMIT, OFFSET, Test},
};

/// `@Trim() @IsString() @MaxLength(max)`.
macro_rules! trimmed {
    ($max:expr) => {
        Declared {
            optional: false,
            trim: true,
            number: false,
            checks: &[
                Check::new(Test::IsString),
                Check::new(Test::MaxLength($max)),
            ],
        }
    };
}

const NAME: Declared<'static> = trimmed!(limits::NAME * 2);
const FUNDER: Declared<'static> = trimmed!(limits::FUNDER * 2);
const LONG_TEXT: Declared<'static> = trimmed!(limits::TEXT * 2);
const NOTE: Declared<'static> = trimmed!(limits::NOTE * 2);
const STATEMENT: Declared<'static> = trimmed!(limits::STATEMENT * 2);
const KIND: Declared<'static> = Declared {
    optional: false,
    trim: false,
    number: false,
    checks: &[Check::said(
        Test::IsIn(&["percent", "fixed"]),
        "Choose a share or a fixed sum.",
    )],
};
const VALUE: Declared<'static> = Declared {
    optional: false,
    trim: false,
    number: true,
    checks: &[Check::said(Test::Int, "Enter the value as a whole number.")],
};
const BUDGET: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: true,
    checks: &[Check::said(
        Test::Int,
        "Enter the budget as a whole amount.",
    )],
};
const SEATS: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: true,
    checks: &[Check::said(
        Test::Int,
        "Enter the number of awards as a whole number.",
    )],
};

/// `@IsArray() @ArrayMaxSize(20) @IsString({ each: true }) @MaxLength(160, { each: true })`.
fn charge_names(name: &str, raw: Option<&Value>) -> Result<Option<Value>, ApiError> {
    let longest = limits::CHARGE_NAME * 2;
    let fits = |v: &Value| {
        v.as_str()
            .is_some_and(|s| crate::http::validator_length(s) <= longest)
    };
    let every = match raw {
        Some(Value::Array(items)) => items.iter().all(fits),
        Some(other) => fits(other),
        None => false,
    };
    if !every {
        return Err(ApiError::invalid(format!(
            "each value in {name} must be shorter than or equal to {longest} characters"
        )));
    }
    match raw {
        Some(Value::Array(items)) if items.len() <= limits::CHARGE_NAMES * 2 => Ok(raw.cloned()),
        _ => Err(ApiError::invalid(format!(
            "{name} must contain no more than {} elements",
            limits::CHARGE_NAMES * 2
        ))),
    }
}

const SCHEME: [(&str, Spec); 11] = [
    ("name", Spec::Declared(&NAME)),
    ("description", Spec::Declared(&LONG_TEXT)),
    ("funder", Spec::Declared(&FUNDER)),
    ("eligibility", Spec::Declared(&LONG_TEXT)),
    ("kind", Spec::Declared(&KIND)),
    ("value", Spec::Declared(&VALUE)),
    ("chargeNames", Spec::Custom(charge_names)),
    (
        "validFrom",
        Spec::Day {
            optional: false,
            message: "Choose the first day it covers.",
        },
    ),
    (
        "validTo",
        Spec::Day {
            optional: false,
            message: "Choose the last day it covers.",
        },
    ),
    ("budget", Spec::Declared(&BUDGET)),
    ("seats", Spec::Declared(&SEATS)),
];

const SCHEME_ID: Declared<'static> = Declared {
    optional: false,
    trim: false,
    number: false,
    checks: &[Check::said(Test::Uuid, "Choose a scheme.")],
};
const STUDENT_ID: Declared<'static> = Declared {
    optional: false,
    trim: false,
    number: false,
    checks: &[Check::said(Test::Uuid, "Choose {a person}.")],
};
const AWARD: [(&str, Spec); 3] = [
    ("schemeId", Spec::Declared(&SCHEME_ID)),
    ("studentId", Spec::Declared(&STUDENT_ID)),
    ("statement", Spec::Declared(&STATEMENT)),
];

const DECISION: Declared<'static> = Declared {
    optional: false,
    trim: false,
    number: false,
    checks: &[Check::said(
        Test::IsIn(&["approve", "reject"]),
        "Approve or decline.",
    )],
};
const DECIDE: [(&str, Spec); 2] = [
    ("decision", Spec::Declared(&DECISION)),
    ("note", Spec::Declared(&NOTE)),
];
const REVOKE: [(&str, Spec); 1] = [("reason", Spec::Declared(&NOTE))];

/// The statuses an award passes through.
pub const AWARD_STATUSES: [&str; 4] = ["pending", "approved", "rejected", "revoked"];
const AWARD_STATUS: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: false,
    checks: &[Check::new(Test::IsIn(&AWARD_STATUSES))],
};
const ANY_UUID: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: false,
    checks: &[Check::new(Test::Uuid)],
};
const SEARCH: Declared<'static> = Declared {
    optional: true,
    trim: true,
    number: false,
    checks: &[Check::new(Test::IsString), Check::new(Test::MaxLength(80))],
};
const AWARDS_QUERY: [(&str, Spec); 6] = [
    ("status", Spec::Blank(&AWARD_STATUS)),
    ("schemeId", Spec::Blank(&ANY_UUID)),
    ("studentId", Spec::Blank(&ANY_UUID)),
    ("q", Spec::Blank(&SEARCH)),
    ("limit", Spec::Declared(&LIMIT)),
    ("offset", Spec::Declared(&OFFSET)),
];
const SCHEME_STATUS: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: false,
    checks: &[Check::new(Test::IsIn(&["open", "closed"]))],
};
const SCHEMES_QUERY: [(&str, Spec); 1] = [("status", Spec::Blank(&SCHEME_STATUS))];

/// A scheme as it is written (`SchemeBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn scheme_body(body: &Value) -> Result<Kept, ApiError> {
    check_all(body, &SCHEME)
}

/// An application (`AwardBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn award_body(body: &Value) -> Result<Kept, ApiError> {
    check_all(body, &AWARD)
}

/// The answer to an application (`DecisionBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn decision_body(body: &Value) -> Result<Kept, ApiError> {
    check_all(body, &DECIDE)
}

/// Why an award is taken back (`RevokeBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn revoke_body(body: &Value) -> Result<Kept, ApiError> {
    check_all(body, &REVOKE)
}

/// The awards list's query string (`AwardQueryDto`), as an object.
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn awards_query(query: &Value) -> Result<Kept, ApiError> {
    check_all(query, &AWARDS_QUERY)
}

/// The schemes list's query string (`SchemeQueryDto`), as an object.
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn schemes_query(query: &Value) -> Result<Kept, ApiError> {
    check_all(query, &SCHEMES_QUERY)
}
