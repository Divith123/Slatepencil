//! Laws the forms and requests rules keep for any input.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_operations::{
    forms::{
        QuestionType, answer_problems, blank_question, clean_answers, normalize_question,
        read_questions,
    },
    requests::{is_working_day, request_label, request_number, school_days},
};
use proptest::prelude::*;
use serde_json::{Value, json};

fn answer() -> impl Strategy<Value = Value> {
    prop_oneof![
        ".{0,20}".prop_map(Value::from),
        any::<i32>().prop_map(Value::from),
        any::<bool>().prop_map(Value::from),
        prop::collection::vec(".{0,5}".prop_map(Value::from), 0..4).prop_map(Value::from),
        Just(Value::Null),
    ]
}

proptest! {
    #[test]
    fn cleaning_answers_twice_is_cleaning_them_once(a in answer(), b in answer()) {
        let questions = vec![
            blank_question("aaa1", QuestionType::Text),
            blank_question("bbb2", QuestionType::Multi),
        ];
        let given = json!({"aaa1": a, "bbb2": b, "stray": 1});
        let once = Value::Object(clean_answers(&questions, &given));
        let twice = Value::Object(clean_answers(&questions, &once));
        prop_assert_eq!(&once, &twice);
        prop_assert!(!once.as_object().unwrap().contains_key("stray"));
    }

    #[test]
    fn a_question_read_from_a_screen_is_already_in_its_stored_form(label in ".{0,40}", options in prop::collection::vec(".{0,12}", 0..6)) {
        let raw = json!({"id": "abc1", "type": "choice", "label": label, "options": options});
        let kept = read_questions(&[raw]).unwrap();
        prop_assert_eq!(normalize_question(&kept[0]), kept[0].clone());
    }

    #[test]
    fn answers_to_nothing_are_never_fit_when_something_is_given(key in "[a-z]{4}") {
        let problems = answer_problems(&[], &json!({ key: "x" }));
        prop_assert_eq!(problems.len(), 1);
    }

    #[test]
    fn the_number_people_quote_finds_the_request(n in 0_i64..=999_999_999) {
        prop_assert_eq!(request_number(&request_label(n)), Some(i32::try_from(n).unwrap()));
        prop_assert_eq!(request_number(&n.to_string()), Some(i32::try_from(n).unwrap()));
    }

    #[test]
    fn the_school_days_of_a_leave_are_working_days_in_order_inside_the_leave(start in 0_i64..400, length in 0_i64..40, saturdays in "(none|second|first-third|second-fourth)") {
        let from = domain_core::calendar::add_days("2026-01-01", start).unwrap();
        let to = domain_core::calendar::add_days(&from, length).unwrap();
        let week: Vec<String> = ["mon", "tue", "wed", "thu", "fri", "sat"].map(String::from).to_vec();
        let days = school_days(&from, &to, &week, &saturdays, &[]);
        prop_assert!(days.windows(2).all(|w| w[0] < w[1]));
        prop_assert!(days.iter().all(|d| d.as_str() >= from.as_str() && d.as_str() <= to.as_str() && is_working_day(d, &week, &saturdays)));
    }
}
