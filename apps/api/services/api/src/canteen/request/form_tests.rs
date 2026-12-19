//! Unit tests of the request fields the canteen and the cards share.

use serde_json::json;

use super::*;
use crate::http::Test;

const NAMES: [ListCheck; 3] = [
    ListCheck::said(ListTest::IsArray, "A list."),
    ListCheck::new(ListTest::MaxSize(2)),
    ListCheck::said(ListTest::EachIn(&["a", "b"]), "From the list."),
];
const ITEM: [(&str, Judge); 1] = [(
    "n",
    Judge::Declared(&number(false, &[Check::said(Test::Int, "Whole.")])),
)];
const RULES: [(&str, Judge); 4] = [
    (
        "names",
        Judge::List(List {
            optional: false,
            checks: &NAMES,
            nested: None,
        }),
    ),
    (
        "on",
        Judge::Boolean {
            optional: true,
            message: None,
        },
    ),
    (
        "day",
        Judge::Date {
            optional: true,
            blank_is_absent: true,
            message: DATE_SAID,
        },
    ),
    (
        "rows",
        Judge::List(List {
            optional: true,
            checks: &[],
            nested: Some(&ITEM),
        }),
    ),
];

fn said(body: &Value) -> String {
    check(body, &RULES).unwrap_err().to_string()
}

#[test]
fn the_last_list_decorator_written_is_judged_first() {
    assert_eq!(
        said(&json!({})),
        "From the list.",
        "a missing list is not in the list"
    );
    assert_eq!(
        said(&json!({"names": "a"})),
        "names must contain no more than 2 elements",
        "a lone value that is in the list still is not a list of at most two"
    );
    assert_eq!(said(&json!({"names": "c"})), "From the list.");
    assert_eq!(
        said(&json!({"names": ["a", "b", "a"]})),
        "names must contain no more than 2 elements"
    );
    assert_eq!(said(&json!({"names": ["a", "c"]})), "From the list.");
}

#[test]
fn booleans_dates_and_nested_rows_are_judged_as_the_pipe_judged_them() {
    let names = json!({"names": ["a"]});
    let with = |extra: Value| {
        let mut body = names.clone();
        body[extra
            .as_object()
            .and_then(|o| o.keys().next())
            .cloned()
            .unwrap_or_default()] = extra
            .as_object()
            .and_then(|o| o.values().next())
            .cloned()
            .unwrap_or_default();
        body
    };
    assert_eq!(
        said(&with(json!({"on": "yes"}))),
        "on must be a boolean value"
    );
    assert_eq!(said(&with(json!({"day": "2026-1-01"}))), DATE_SAID);
    assert_eq!(
        said(&with(json!({"rows": [null]}))),
        "each value in nested property rows must be either object or array"
    );
    assert_eq!(said(&with(json!({"rows": [{"n": "x"}]}))), "Whole.");
    let kept = check(
        &json!({"names": ["a"], "day": "", "rows": [[1], {"n": "3", "z": 1}], "on": null}),
        &RULES,
    )
    .unwrap();
    assert_eq!(
        kept.into_value(),
        json!({"names": ["a"], "on": null, "rows": [[1], {"n": 3}]}),
        "a blank day is absent; undeclared fields are dropped; a list in the list is let through"
    );
}

#[test]
fn a_day_that_matches_the_pattern_must_still_exist() {
    let kept = |day: &str| check(&json!({"names": [], "day": day}), &RULES).unwrap();
    assert_eq!(real_day(&kept("2026-11-06")).unwrap(), Some("2026-11-06"));
    assert!(real_day(&kept("2026-13-45")).is_err());
    assert_eq!(real_day(&kept("")).unwrap(), None);
}
