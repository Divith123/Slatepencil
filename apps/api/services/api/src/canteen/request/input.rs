//! The counter's and the wallets' request bodies and query strings, judged as `canteen.dto.ts`
//! declared them. `tests/parity/campus/canteen_dto.rs` holds each one to the legacy pipe on seeded input.

use api_contract::ApiError;
use domain_campus::canteen::{CANTEEN_EVENT_KINDS, LEDGER_KINDS, TOPUP_METHODS};
use serde_json::Value;

use crate::canteen::request::form::{
    DATE_SAID, Judge, Kept, List, ListCheck, ListTest, PAGE, check, number, optional, required,
    required_trimmed, trimmed,
};
use crate::http::{Check, Declared, Params, Test, query_object};

const DAY: Judge = Judge::Date {
    optional: true,
    blank_is_absent: false,
    message: DATE_SAID,
};
const NAME_Q: Declared<'static> =
    optional(&[Check::new(Test::IsString), Check::new(Test::MaxLength(80))]);
const ANY_UUID: Declared<'static> = optional(&[Check::new(Test::Uuid)]);
const STUDENT: Declared<'static> = required(&[Check::said(Test::Uuid, "Choose {a person}.")]);

/// A search, as `LookupQueryDto`, `WalletsQueryDto` and `DietsQueryDto` declare it.
pub(in crate::canteen) const SEARCH_Q: (&str, Judge) = ("q", Judge::Declared(&NAME_Q));

const DISH: Declared<'static> =
    required(&[Check::said(Test::Uuid, "Choose a dish from the menu.")]);
const QTY: Declared<'static> = number(
    false,
    &[
        Check::said(Test::Max(20), "Order at most 20 of a dish."),
        Check::said(Test::Min(1), "Order at least one."),
        Check::said(Test::Int, "Give a whole number of portions."),
    ],
);
const ORDER_LINE: [(&str, Judge); 2] = [
    ("itemId", Judge::Declared(&DISH)),
    ("qty", Judge::Declared(&QTY)),
];
const REQUEST_KEY: Declared<'static> =
    trimmed(&[Check::new(Test::MaxLength(64)), Check::new(Test::IsString)]);
const ORDER: [(&str, Judge); 3] = [
    ("studentId", Judge::Declared(&STUDENT)),
    (
        "lines",
        Judge::List(List {
            optional: false,
            checks: &[
                ListCheck::said(
                    ListTest::MaxSize(30),
                    "An order holds at most 30 different dishes.",
                ),
                ListCheck::said(ListTest::NotEmpty, "Add something to the order."),
                ListCheck::said(ListTest::IsArray, "Add something to the order."),
            ],
            nested: Some(&ORDER_LINE),
        }),
    ),
    ("clientRequestId", Judge::Declared(&REQUEST_KEY)),
];

const ORDER_STATUS: Declared<'static> = optional(&[Check::new(Test::IsIn(&["paid", "refunded"]))]);
const ORDERS_QUERY: [(&str, Judge); 5] = [
    ("day", DAY),
    ("studentId", Judge::Declared(&ANY_UUID)),
    ("status", Judge::Declared(&ORDER_STATUS)),
    PAGE[0],
    PAGE[1],
];

const TOPUP_AMOUNT: Declared<'static> = number(
    false,
    &[
        Check::said(
            Test::Max(100_000_000),
            "That is more than one top-up may be.",
        ),
        Check::said(Test::Min(1), "Give an amount above nothing."),
        Check::said(Test::Int, "Give the amount in whole minor units."),
    ],
);
const METHOD: Declared<'static> = required(&[Check::said(
    Test::IsIn(&TOPUP_METHODS),
    "Say how it was paid.",
)]);
const REFERENCE: Declared<'static> =
    trimmed(&[Check::new(Test::MaxLength(60)), Check::new(Test::IsString)]);
const NOTE: Declared<'static> =
    trimmed(&[Check::new(Test::MaxLength(200)), Check::new(Test::IsString)]);
const TOPUP: [(&str, Judge); 6] = [
    ("studentId", Judge::Declared(&STUDENT)),
    ("amount", Judge::Declared(&TOPUP_AMOUNT)),
    ("method", Judge::Declared(&METHOD)),
    ("reference", Judge::Declared(&REFERENCE)),
    ("note", Judge::Declared(&NOTE)),
    ("clientRequestId", Judge::Declared(&REQUEST_KEY)),
];

const WALLETS_QUERY: [(&str, Judge); 3] = [SEARCH_Q, PAGE[0], PAGE[1]];

const LEDGER_KIND: Declared<'static> = optional(&[Check::new(Test::IsIn(&LEDGER_KINDS))]);
const LEDGER_QUERY: [(&str, Judge); 5] = [
    ("studentId", Judge::Declared(&ANY_UUID)),
    ("day", DAY),
    ("kind", Judge::Declared(&LEDGER_KIND)),
    PAGE[0],
    PAGE[1],
];

const EVENT_KIND: Declared<'static> = optional(&[Check::new(Test::IsIn(&CANTEEN_EVENT_KINDS))]);
const LOG_QUERY: [(&str, Judge); 3] = [("kind", Judge::Declared(&EVENT_KIND)), PAGE[0], PAGE[1]];

const REASON_SAID: &str = "Say why, so the record shows the reason.";
const REASON: Declared<'static> = required_trimmed(&[
    Check::said(
        Test::MaxLength(200),
        "Keep the reason under 200 characters.",
    ),
    Check::said(Test::NotEmpty, REASON_SAID),
    Check::said(Test::IsString, REASON_SAID),
]);
const RESTOCK: Judge = Judge::Boolean {
    optional: true,
    message: None,
};
const REFUND: [(&str, Judge); 2] = [("restock", RESTOCK), ("reason", Judge::Declared(&REASON))];

const CORRECTION_SAID: &str = "That is more than one correction may be.";
const DELTA: Declared<'static> = number(
    false,
    &[
        Check::said(Test::Max(100_000_000), CORRECTION_SAID),
        Check::said(Test::Min(-100_000_000), CORRECTION_SAID),
        Check::said(Test::Int, "Give the amount in whole minor units."),
    ],
);
const ADJUST: [(&str, Judge); 3] = [
    ("studentId", Judge::Declared(&STUDENT)),
    ("delta", Judge::Declared(&DELTA)),
    ("reason", Judge::Declared(&REASON)),
];

const LIMIT_AMOUNT: Declared<'static> = number(
    true,
    &[
        Check::new(Test::Max(100_000_000)),
        Check::said(
            Test::Min(1),
            "A limit must be above nothing; clear it to remove the limit.",
        ),
        Check::said(Test::Int, "Give the limit in whole minor units."),
    ],
);
const LIMIT: [(&str, Judge); 1] = [("limit", Judge::Declared(&LIMIT_AMOUNT))];

const DAY_QUERY: [(&str, Judge); 1] = [("day", DAY)];

/// `LookupQueryDto`: the search at the counter.
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn lookup_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &[SEARCH_Q])
}

/// `OrderBody`: what the till sends.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn order_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &ORDER)
}

/// `OrdersQueryDto`.
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn orders_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &ORDERS_QUERY)
}

/// `TopupBody`.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn topup_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &TOPUP)
}

/// `WalletsQueryDto`.
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn wallets_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &WALLETS_QUERY)
}

/// `LedgerQueryDto`.
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn ledger_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &LEDGER_QUERY)
}

/// `LogQueryDto`: the canteen's log.
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn log_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &LOG_QUERY)
}

/// `RefundBody`.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn refund_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &REFUND)
}

/// `AdjustBody`.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn adjust_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &ADJUST)
}

/// `LimitBody`.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn limit_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &LIMIT)
}

/// `DayQueryDto`.
///
/// # Errors
///
/// "Use a date written as YYYY-MM-DD."
pub fn day_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &DAY_QUERY)
}

/// A query string judged by `judge`.
pub(in crate::canteen) fn query(
    params: &Params,
    judge: fn(&Value) -> Result<Kept, ApiError>,
) -> Result<Kept, ApiError> {
    judge(&query_object(params))
}

/// The request id a till or a screen chose for one attempt, trimmed; `None` when it chose none.
pub(in crate::canteen) fn request_key(kept: &Kept) -> Option<String> {
    kept.text("clientRequestId")
        .filter(|key| !key.is_empty())
        .map(str::to_owned)
}

pub(in crate::canteen) use crate::canteen::request::form::real_day;

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_request_id_is_trimmed_and_blank_means_none() {
        let key = |value: Value| {
            request_key(&topup_body(&json!({
            "studentId": "3f2c1a9e-0000-4000-8000-000000000001", "amount": 5, "method": "cash", "clientRequestId": value
        })).unwrap())
        };
        assert_eq!(key(json!("  abc-123  ")), Some("abc-123".to_owned()));
        assert_eq!(key(json!("   ")), None);
        assert_eq!(key(Value::Null), None);
    }
}
