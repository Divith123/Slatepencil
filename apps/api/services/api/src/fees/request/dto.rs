//! The fee structure's and the charges' request bodies and query strings, judged as
//! `fees/dto/fees.dto.ts` declared them. `tests/parity/finance/fees_dto.rs` holds each one to the legacy
//! pipe on seeded input.

use api_contract::ApiError;
use serde_json::Value;

use crate::fees::{
    request::input::MAX_AMOUNT,
    request::kit::{Kept, Spec, check_all, flag},
};
use crate::http::{
    Check, Declared, PAGE_RULES, Params, Rule, SEARCH_RULE, Test, check, is_uuid, query_object,
};

const NAME_SAID: &str = "Keep the name under 80 characters.";
const AMOUNT_SAID: &str = "Enter an amount above zero.";
const DAY_SAID: &str = "Choose the date it falls due.";

const FEE_NAME: Declared<'static> = Declared {
    optional: false,
    trim: true,
    number: false,
    checks: &[
        Check::said(Test::IsString, "Give the fee a name."),
        Check::said(Test::NotEmpty, "Give the fee a name."),
        Check::said(Test::MaxLength(80), NAME_SAID),
    ],
};
const FEE_NAME_OPTIONAL: Declared<'static> = Declared {
    optional: true,
    ..FEE_NAME
};
const CHARGE_NAME: Declared<'static> = Declared {
    optional: false,
    trim: true,
    number: false,
    checks: &[
        Check::said(Test::IsString, "Give the charge a name."),
        Check::said(Test::NotEmpty, "Give the charge a name."),
        Check::said(Test::MaxLength(80), NAME_SAID),
    ],
};
const CHARGE_NAME_OPTIONAL: Declared<'static> = Declared {
    optional: true,
    ..CHARGE_NAME
};
const AMOUNT: Declared<'static> = Declared {
    optional: false,
    trim: false,
    number: true,
    checks: &[
        Check::said(Test::Int, AMOUNT_SAID),
        Check::said(Test::Min(1), AMOUNT_SAID),
        Check::said(Test::Max(MAX_AMOUNT), AMOUNT_SAID),
    ],
};
const AMOUNT_OPTIONAL: Declared<'static> = Declared {
    optional: true,
    ..AMOUNT
};
const CLASS_ID: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: false,
    checks: &[Check::said(Test::Uuid, "Choose one of the {group.many}.")],
};
const DISCOUNT_SAID: &str = "Enter the discount as an amount.";
const DISCOUNT: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: true,
    checks: &[
        Check::said(Test::Int, DISCOUNT_SAID),
        Check::said(Test::Min(0), DISCOUNT_SAID),
        Check::new(Test::Max(MAX_AMOUNT)),
    ],
};
const DISCOUNT_NOTE: Declared<'static> = Declared {
    optional: true,
    trim: true,
    number: false,
    checks: &[Check::new(Test::IsString), Check::new(Test::MaxLength(200))],
};

/// Whether `@IsUUID("all", { each: true })` accepts the value: every entry of a list, or the value
/// itself when it is not a list.
fn every_uuid(value: &Value) -> bool {
    match value {
        Value::Array(items) => items.iter().all(|v| v.as_str().is_some_and(is_uuid)),
        other => other.as_str().is_some_and(is_uuid),
    }
}

fn class_ids(name: &str, raw: Option<&Value>) -> Result<Option<Value>, ApiError> {
    let Some(value) = raw.filter(|v| !v.is_null()) else {
        return Ok(raw.cloned());
    };
    if !every_uuid(value) {
        return Err(ApiError::invalid("Choose from the {group.many} listed."));
    }
    match value {
        Value::Array(items) if items.len() <= 200 => Ok(raw.cloned()),
        _ => Err(ApiError::invalid(format!(
            "{name} must contain no more than 200 elements"
        ))),
    }
}

fn student_ids(_: &str, raw: Option<&Value>) -> Result<Option<Value>, ApiError> {
    let value = raw.unwrap_or(&Value::Null);
    if !every_uuid(value) {
        return Err(ApiError::invalid(
            "One of those {person.many} was not found.",
        ));
    }
    match value {
        Value::Array(items) if items.len() > 500 => Err(ApiError::invalid(
            "Charge at most 500 {person.many} at a time.",
        )),
        Value::Array(items) if items.is_empty() => {
            Err(ApiError::invalid("Choose at least one {person}."))
        }
        Value::Array(_) => Ok(raw.cloned()),
        _ => Err(ApiError::invalid(
            "Charge at most 500 {person.many} at a time.",
        )),
    }
}

const fn day(optional: bool, message: &'static str) -> Spec {
    Spec::Day { optional, message }
}

const FEE_ITEM: [(&str, Spec); 5] = [
    ("name", Spec::Declared(&FEE_NAME)),
    ("amount", Spec::Declared(&AMOUNT)),
    ("dueDate", day(false, DAY_SAID)),
    ("classId", Spec::Blank(&CLASS_ID)),
    ("classIds", Spec::Custom(class_ids)),
];
const FEE_ITEM_CHANGES: [(&str, Spec); 5] = [
    ("name", Spec::Declared(&FEE_NAME_OPTIONAL)),
    ("amount", Spec::Declared(&AMOUNT_OPTIONAL)),
    ("dueDate", day(true, DAY_SAID)),
    ("classId", Spec::Blank(&CLASS_ID)),
    ("classIds", Spec::Custom(class_ids)),
];
const CHARGES: [(&str, Spec); 6] = [
    ("studentIds", Spec::Custom(student_ids)),
    ("name", Spec::Declared(&CHARGE_NAME)),
    ("amount", Spec::Declared(&AMOUNT)),
    ("dueDate", day(false, DAY_SAID)),
    ("discount", Spec::Declared(&DISCOUNT)),
    ("discountNote", Spec::Declared(&DISCOUNT_NOTE)),
];
const CHARGE_CHANGES: [(&str, Spec); 5] = [
    ("name", Spec::Declared(&CHARGE_NAME_OPTIONAL)),
    ("amount", Spec::Declared(&AMOUNT_OPTIONAL)),
    ("dueDate", day(true, DAY_SAID)),
    ("discount", Spec::Declared(&DISCOUNT)),
    ("discountNote", Spec::Declared(&DISCOUNT_NOTE)),
];
const CHARGE_RUN: [(&str, Spec); 1] = [("dryRun", Spec::Custom(flag))];

const ANY_CLASS: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: false,
    checks: &[Check::new(Test::Uuid)],
};
const DUES_STATUS: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: false,
    checks: &[Check::new(Test::IsIn(&["due", "overdue", "paid"]))],
};
const DUES_SORT: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: false,
    checks: &[Check::new(Test::IsIn(&["name", "balance", "due"]))],
};
const DUES: [(&str, Rule); 6] = [
    ("classId", Rule::Declared(&ANY_CLASS)),
    ("status", Rule::Declared(&DUES_STATUS)),
    ("sort", Rule::Declared(&DUES_SORT)),
    PAGE_RULES[0],
    PAGE_RULES[1],
    SEARCH_RULE,
];

/// A line of the fee structure (`FeeItemBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn fee_item_body(body: &Value) -> Result<Kept, ApiError> {
    check_all(body, &FEE_ITEM)
}

/// What can change on a fee already set (`FeeItemChanges`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn fee_item_changes(body: &Value) -> Result<Kept, ApiError> {
    check_all(body, &FEE_ITEM_CHANGES)
}

/// An amount raised against students (`ChargesBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn charges_body(body: &Value) -> Result<Kept, ApiError> {
    check_all(body, &CHARGES)
}

/// What can change on a charge already raised (`ChargeChanges`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn charge_changes(body: &Value) -> Result<Kept, ApiError> {
    check_all(body, &CHARGE_CHANGES)
}

/// Whether to count the students first (`ChargeRunBody`).
///
/// # Errors
///
/// "dryRun must be a boolean value".
pub fn charge_run_body(body: &Value) -> Result<Kept, ApiError> {
    check_all(body, &CHARGE_RUN)
}

/// The dues list's query string (`DuesQueryDto`), as an object.
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn dues_query(query: &Value) -> Result<Value, ApiError> {
    check(query, &DUES).map(crate::http::Checked::into_value)
}

/// The dues list's query string from the request.
pub(in crate::fees) fn dues_params(params: &Params) -> Result<Value, ApiError> {
    dues_query(&query_object(params))
}
