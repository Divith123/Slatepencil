//! The menu's, the meal plans' and the diet records' request bodies and query strings, judged as
//! `menus.dto.ts` declared them. `tests/parity/campus/canteen_dto.rs` holds each one to the legacy pipe.

use api_contract::ApiError;
use domain_campus::canteen::{ALLERGENS, DIETS, SLOTS};
use serde_json::Value;

use crate::canteen::{
    request::form::{
        Judge, Kept, List, ListCheck, ListTest, PAGE, check, number, optional, required,
        required_trimmed, trimmed,
    },
    request::input::SEARCH_Q,
};
use crate::http::{Check, Declared, Test};

const STUDENT: Declared<'static> = required(&[Check::said(Test::Uuid, "Choose {a person}.")]);
const ANY_UUID: Declared<'static> = optional(&[Check::new(Test::Uuid)]);

const RETIRED: Declared<'static> = optional(&[Check::new(Test::IsIn(&["true", "false"]))]);
const ITEMS_QUERY: [(&str, Judge); 1] = [("retired", Judge::Declared(&RETIRED))];

const ITEM_NAME: Declared<'static> = required_trimmed(&[
    Check::said(Test::MaxLength(80), "Keep the name under 80 characters."),
    Check::said(Test::NotEmpty, "Give the dish a name."),
    Check::said(Test::IsString, "Give the dish a name."),
]);
const ITEM_SLOT: Declared<'static> = required(&[Check::said(
    Test::IsIn(&SLOTS),
    "Choose the meal it is served at.",
)]);
const ITEM_PRICE: Declared<'static> = number(
    false,
    &[
        Check::said(Test::Max(100_000_000), "That price is too high."),
        Check::said(Test::Min(0), "A price cannot be below nothing."),
        Check::said(Test::Int, "Give the price in whole minor units."),
    ],
);
const WEEKDAYS: Declared<'static> = number(
    true,
    &[
        Check::said(Test::Int, "Choose the days of the week."),
        Check::said(Test::Min(1), "Choose at least one day of the week."),
        Check::said(Test::Max(127), "Choose at least one day of the week."),
    ],
);
const STOCK: Declared<'static> = number(
    true,
    &[
        Check::said(Test::Max(100_000), "That is more than can be counted."),
        Check::said(Test::Min(0), "Stock cannot be below nothing."),
        Check::said(Test::Int, "Give the stock as a whole number."),
    ],
);

const fn list(checks: &'static [ListCheck]) -> Judge {
    Judge::List(List {
        optional: false,
        checks,
        nested: None,
    })
}

const ITEM_ALLERGENS: [ListCheck; 3] = [
    ListCheck::said(
        ListTest::IsArray,
        "List the allergens, or an empty list for none.",
    ),
    ListCheck::new(ListTest::MaxSize(10)),
    ListCheck::said(
        ListTest::EachIn(&ALLERGENS),
        "Choose allergens from the list.",
    ),
];
const ITEM_DIETS: [ListCheck; 3] = [
    ListCheck::said(
        ListTest::IsArray,
        "List the diets it meets, or an empty list for none.",
    ),
    ListCheck::new(ListTest::MaxSize(6)),
    ListCheck::said(ListTest::EachIn(&DIETS), "Choose diets from the list."),
];
const DIET_ALLERGENS: [ListCheck; 3] = [
    ListCheck::said(
        ListTest::IsArray,
        "List the allergens, or an empty list for none.",
    ),
    ListCheck::new(ListTest::MaxSize(10)),
    ListCheck::said(
        ListTest::EachIn(&ALLERGENS),
        "Choose allergens from the list.",
    ),
];
const DIET_DIETS: [ListCheck; 3] = [
    ListCheck::said(
        ListTest::IsArray,
        "List the diets, or an empty list for none.",
    ),
    ListCheck::new(ListTest::MaxSize(6)),
    ListCheck::said(ListTest::EachIn(&DIETS), "Choose diets from the list."),
];

const fn said_boolean(message: &'static str) -> Judge {
    Judge::Boolean {
        optional: false,
        message: Some(message),
    }
}

const ITEM: [(&str, Judge); 10] = [
    ("name", Judge::Declared(&ITEM_NAME)),
    ("slot", Judge::Declared(&ITEM_SLOT)),
    ("price", Judge::Declared(&ITEM_PRICE)),
    ("allergens", list(&ITEM_ALLERGENS)),
    ("diets", list(&ITEM_DIETS)),
    (
        "checked",
        said_boolean("Say whether the ingredients were checked."),
    ),
    (
        "planMeal",
        said_boolean("Say whether a meal plan can cover it."),
    ),
    ("available", said_boolean("Say whether it is on sale.")),
    ("weekdays", Judge::Declared(&WEEKDAYS)),
    ("stock", Judge::Declared(&STOCK)),
];

const PLAN_NAME: Declared<'static> = required_trimmed(&[
    Check::said(Test::MaxLength(80), "Keep the name under 80 characters."),
    Check::said(Test::NotEmpty, "Give the plan a name."),
    Check::said(Test::IsString, "Give the plan a name."),
]);
const PLAN_SLOT: Declared<'static> = required(&[Check::said(
    Test::IsIn(&SLOTS),
    "Choose the meal it covers.",
)]);
const PLAN_PRICE: Declared<'static> = number(
    false,
    &[
        Check::said(Test::Max(100_000_000), "That price is too high."),
        Check::said(Test::Min(1), "A plan costs something."),
        Check::said(Test::Int, "Give the price in whole minor units."),
    ],
);
const PLAN: [(&str, Judge); 4] = [
    ("name", Judge::Declared(&PLAN_NAME)),
    ("slot", Judge::Declared(&PLAN_SLOT)),
    ("price", Judge::Declared(&PLAN_PRICE)),
    ("weekdays", Judge::Declared(&WEEKDAYS)),
];

const PLAN_ID: Declared<'static> = required(&[Check::said(Test::Uuid, "Choose a plan.")]);
const ENROL: [(&str, Judge); 4] = [
    ("studentId", Judge::Declared(&STUDENT)),
    ("planId", Judge::Declared(&PLAN_ID)),
    (
        "fromDay",
        Judge::Date {
            optional: false,
            blank_is_absent: false,
            message: "Choose the first day of the plan.",
        },
    ),
    (
        "toDay",
        Judge::Date {
            optional: false,
            blank_is_absent: false,
            message: "Choose the last day of the plan.",
        },
    ),
];

const ENROLMENT_STATE: Declared<'static> = optional(&[Check::new(Test::IsIn(&[
    "upcoming",
    "running",
    "ended",
    "cancelled",
]))]);
const ENROLMENTS_QUERY: [(&str, Judge); 4] = [
    ("studentId", Judge::Declared(&ANY_UUID)),
    ("state", Judge::Declared(&ENROLMENT_STATE)),
    PAGE[0],
    PAGE[1],
];

const DIET_NOTE: Declared<'static> = trimmed(&[
    Check::said(Test::MaxLength(300), "Keep the note under 300 characters."),
    Check::new(Test::IsString),
]);
const DIET: [(&str, Judge); 3] = [
    ("allergens", list(&DIET_ALLERGENS)),
    ("diets", list(&DIET_DIETS)),
    ("note", Judge::Declared(&DIET_NOTE)),
];

const DIETS_QUERY: [(&str, Judge); 3] = [SEARCH_Q, PAGE[0], PAGE[1]];

/// `ItemsQueryDto`: whether retired dishes and plans are listed too.
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn items_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &ITEMS_QUERY)
}

/// `ItemBody`: a dish, written out in full each time it is saved.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn item_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &ITEM)
}

/// `PlanBody`.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn plan_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &PLAN)
}

/// `EnrolBody`.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn enrol_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &ENROL)
}

/// `EnrolmentsQueryDto`.
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn enrolments_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &ENROLMENTS_QUERY)
}

/// `DietBody`.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn diet_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &DIET)
}

/// `DietsQueryDto`.
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn diets_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &DIETS_QUERY)
}
