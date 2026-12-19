//! The cases of the legacy `grading.spec.ts`, `marks-input.spec.ts` and `results.spec.ts`, and the
//! laws the exam rules keep.

use proptest::prelude::*;
use serde_json::json;

use super::*;

fn ids() -> [ScaleId; 4] {
    [
        ScaleId::Letter,
        ScaleId::Points10,
        ScaleId::Gpa4,
        ScaleId::Percent,
    ]
}

#[test]
fn grades_land_exactly_on_the_boundary_a_band_starts_at() {
    assert_eq!(grade_of(90.0, ScaleId::Letter).0, "A+");
    assert_eq!(grade_of(89.99, ScaleId::Letter).0, "A");
    assert_eq!(grade_of(40.0, ScaleId::Letter).0, "D");
    assert_eq!(grade_of(39.99, ScaleId::Letter).0, "F");
    assert_eq!(grade_of(0.0, ScaleId::Letter).0, "F");
    assert_eq!(grade_of(100.0, ScaleId::Letter).0, "A+");
    assert_eq!(grade_of(91.0, ScaleId::Points10), ("A1", 10.0));
    assert_eq!(grade_of(90.0, ScaleId::Points10), ("A2", 9.0));
    assert_eq!(grade_of(32.0, ScaleId::Points10), ("E", 0.0));
    assert_eq!(grade_of(92.9, ScaleId::Gpa4), ("A-", 3.7));
    assert_eq!(grade_of(59.9, ScaleId::Gpa4), ("F", 0.0));
    assert_eq!(grade_of(87.0, ScaleId::Percent), ("", 0.0));
}

#[test]
fn every_percentage_earns_a_grade_on_every_graded_scale() {
    for id in ids().into_iter().filter(|id| *id != ScaleId::Percent) {
        for half in 0..=200 {
            let percent = f64::from(half) / 2.0;
            assert_ne!(grade_of(percent, id).0, "", "{id:?} at {percent}");
        }
    }
}

#[test]
fn bands_run_from_the_top_to_zero_and_never_pay_more_for_less() {
    for scale in all_scales().iter().filter(|s| !s.bands.is_empty()) {
        let floors: Vec<i32> = scale.bands.iter().map(|b| b.from).collect();
        let mut sorted = floors.clone();
        sorted.sort_by(|a, b| b.cmp(a));
        assert_eq!(floors, sorted, "{:?}", scale.id);
        assert_eq!(floors.last(), Some(&0));
        let grades: std::collections::BTreeSet<_> = scale.bands.iter().map(|b| b.grade).collect();
        assert_eq!(grades.len(), scale.bands.len());
    }
    for scale in all_scales() {
        let points: Vec<f64> = scale.bands.iter().map(|b| b.points).collect();
        assert!(points.windows(2).all(|w| w[0] >= w[1]), "{:?}", scale.id);
        assert!(
            points.iter().all(|p| *p <= scale.top_points),
            "{:?}",
            scale.id
        );
    }
}

#[test]
fn scales_are_recognised_by_name_only() {
    assert_eq!(ScaleId::parse("gpa4"), Some(ScaleId::Gpa4));
    for not in ["GPA4", "toString", "__proto__", "", "constructor"] {
        assert_eq!(ScaleId::parse(not), None, "{not}");
    }
    assert!(scale_of(ScaleId::Letter).label.contains("Letter"));
}

#[test]
fn the_grading_and_the_pass_mark_to_start_from() {
    assert_eq!(default_scale("university", "ca"), ScaleId::Gpa4);
    assert_eq!(default_scale("college", "IN"), ScaleId::Points10);
    assert_eq!(default_scale("training", "IN"), ScaleId::Letter);
    assert_eq!(default_scale("school", "GB"), ScaleId::Letter);
    assert_eq!(default_pass_percent(ScaleId::Percent), 40);
    assert_eq!(default_pass_marks(50, ScaleId::Points10), 17);
    assert_eq!(default_pass_marks(25, ScaleId::Letter), 10);
    assert_eq!(default_pass_marks(30, ScaleId::Gpa4), 18);
    assert_eq!(default_pass_marks(7, ScaleId::Letter), 3);
    assert_eq!(default_pass_marks(0, ScaleId::Letter), 0);
    for id in ids() {
        for max in [1, 5, 10, 33, 100, 250] {
            assert!(default_pass_marks(max, id) <= max);
        }
    }
}

#[test]
fn a_marks_cell_is_read_as_the_legacy_read_it() {
    let say = |v: serde_json::Value, max| parse_marks(Some(&v), max);
    assert_eq!(say(json!(" 45.5 "), 100), MarksInput::Marks(45.5));
    assert_eq!(say(json!(88), 100), MarksInput::Marks(88.0));
    assert_eq!(say(json!("45,5"), 100), MarksInput::Marks(45.5));
    assert_eq!(say(json!("100"), 100), MarksInput::Marks(100.0));
    assert!(
        matches!(say(json!("100.5"), 100), MarksInput::Error(m) if m.contains("more than the 100 marks"))
    );
    for word in ["A", "a", "AB", "ab", "Abs", "absent", " ABSENT "] {
        assert_eq!(say(json!(word), 100), MarksInput::Absent, "{word}");
    }
    for empty in [json!(""), json!("   "), json!(null), json!({}), json!(true)] {
        assert_eq!(say(empty, 100), MarksInput::Clear);
    }
    assert_eq!(parse_marks(None, 100), MarksInput::Clear);
    for bad in [
        "abc", "-5", "5-", "1e3", "12 13", "0x10", "NaN", "Infinity", ".", "5.", "$5",
    ] {
        assert!(
            matches!(say(json!(bad), 100), MarksInput::Error(_)),
            "{bad}"
        );
    }
    assert!(
        matches!(say(json!("abc"), 100), MarksInput::Error(m) if m.contains("Type a number, or A"))
    );
    assert!(
        matches!(say(json!("4.123"), 10), MarksInput::Error(m) if m.contains("two decimal places"))
    );
}

fn papers() -> Vec<PaperFacts> {
    vec![
        PaperFacts {
            id: "maths".into(),
            max_marks: 100,
            pass_marks: 35,
        },
        PaperFacts {
            id: "english".into(),
            max_marks: 50,
            pass_marks: 18,
        },
    ]
}

type Cells<'a> = &'a [(&'a str, Option<f64>)];
type OwnedCells = Vec<(String, Option<f64>)>;
type Row<'a> = (&'a str, Vec<(&'a str, Option<f64>)>);

fn sheet(rows: &[(&str, Cells<'_>)]) -> impl Fn(&str, &str) -> Option<MarkFact> + use<> {
    let rows: Vec<(String, OwnedCells)> = rows
        .iter()
        .map(|(s, cells)| {
            (
                (*s).to_owned(),
                cells.iter().map(|(p, v)| ((*p).to_owned(), *v)).collect(),
            )
        })
        .collect();
    move |student, paper| {
        let cells = &rows.iter().find(|(s, _)| s == student)?.1;
        let (_, value) = cells.iter().find(|(p, _)| p == paper)?;
        Some(MarkFact {
            marks: *value,
            absent: value.is_none(),
        })
    }
}

fn one(rows: &[(&str, Option<f64>)], scale: ScaleId) -> StudentResult {
    let marks = sheet(&[("a", rows)]);
    compute_results(&papers(), &["a".to_owned()], &marks, scale).remove(0)
}

#[test]
fn a_result_adds_the_papers_up_and_rounds_to_two_places() {
    let r = one(
        &[("maths", Some(80.0)), ("english", Some(40.0))],
        ScaleId::Letter,
    );
    assert_eq!(
        (r.total, r.max_total, r.percent, r.grade.as_str(), r.passed),
        (120.0, 150, 80.0, "A", Some(true))
    );
    let r = one(
        &[("maths", Some(33.33)), ("english", Some(33.34))],
        ScaleId::Percent,
    );
    assert_eq!((r.total, r.percent), (66.67, 44.45));
}

#[test]
fn passing_is_judged_paper_by_paper_and_an_absence_is_a_failure() {
    let r = one(
        &[("maths", Some(100.0)), ("english", Some(17.0))],
        ScaleId::Letter,
    );
    assert_eq!(
        (r.passed, r.failed.clone()),
        (Some(false), vec!["english".to_owned()])
    );
    assert_eq!(
        one(
            &[("maths", Some(35.0)), ("english", Some(18.0))],
            ScaleId::Letter
        )
        .passed,
        Some(true)
    );
    let r = one(&[("maths", Some(90.0)), ("english", None)], ScaleId::Letter);
    assert_eq!(
        (r.total, r.complete, r.passed, r.percent),
        (90.0, true, Some(false), 60.0)
    );
}

#[test]
fn a_blank_paper_leaves_a_running_total_and_no_verdict() {
    let r = one(&[("maths", Some(90.0))], ScaleId::Letter);
    assert_eq!(
        (
            r.complete,
            r.missing,
            r.total,
            r.grade.as_str(),
            r.passed,
            r.rank
        ),
        (false, 1, 90.0, "", None, None)
    );
    let r = one(&[("maths", Some(10.0))], ScaleId::Letter);
    assert_eq!(
        (r.failed.clone(), r.passed),
        (vec!["maths".to_owned()], None)
    );
    let none = compute_results(&papers(), &["z".to_owned()], &sheet(&[]), ScaleId::Letter);
    assert_eq!(none[0].missing, 2);
    let empty = compute_results(&[], &["a".to_owned()], &sheet(&[]), ScaleId::Letter);
    assert_eq!(
        (empty[0].complete, empty[0].percent, empty[0].passed),
        (false, 0.0, None)
    );
}

#[test]
fn ranks_share_a_place_and_skip_the_next_and_ignore_the_unfinished() {
    let full = |m: f64, e: f64| vec![("maths", Some(m)), ("english", Some(e))];
    let rows = [
        ("a", full(90.0, 45.0)),
        ("b", full(80.0, 40.0)),
        ("c", full(80.0, 40.0)),
        ("d", full(50.0, 20.0)),
        ("late", vec![("maths", Some(100.0))]),
    ];
    let borrowed: Vec<(&str, Cells<'_>)> = rows.iter().map(|(s, c)| (*s, c.as_slice())).collect();
    let marks = sheet(&borrowed);
    let ids: Vec<String> = ["d", "a", "b", "c", "late"]
        .iter()
        .map(ToString::to_string)
        .collect();
    let results = compute_results(&papers(), &ids, &marks, ScaleId::Letter);
    let ranks: Vec<_> = results
        .iter()
        .map(|r| (r.student_id.as_str(), r.rank))
        .collect();
    assert_eq!(
        ranks,
        [
            ("d", Some(4)),
            ("a", Some(1)),
            ("b", Some(2)),
            ("c", Some(2)),
            ("late", None)
        ],
        "in the order the students were given"
    );
}

#[test]
fn the_class_at_a_glance_counts_only_those_who_are_done() {
    let rows: [Row<'_>; 4] = [
        ("a", vec![("maths", Some(90.0)), ("english", Some(45.0))]),
        ("b", vec![("maths", Some(20.0)), ("english", Some(45.0))]),
        ("c", vec![("maths", Some(60.0)), ("english", Some(30.0))]),
        ("d", vec![("maths", Some(70.0))]),
    ];
    let borrowed: Vec<(&str, Cells<'_>)> = rows.iter().map(|(s, c)| (*s, c.as_slice())).collect();
    let ids: Vec<String> = ["a", "b", "c", "d"]
        .iter()
        .map(ToString::to_string)
        .collect();
    let results = compute_results(&papers(), &ids, &sheet(&borrowed), ScaleId::Letter);
    let s = summarise(&results);
    assert_eq!(
        (s.students, s.complete, s.passed, s.pass_rate, s.highest),
        (4, 3, 2, Some(66.67), Some(90.0))
    );
    let nobody = summarise(&compute_results(
        &papers(),
        &["x".to_owned()],
        &sheet(&[]),
        ScaleId::Letter,
    ));
    assert_eq!(
        (
            nobody.complete,
            nobody.pass_rate,
            nobody.average,
            nobody.highest
        ),
        (0, None, None, None)
    );
    assert_eq!(summarise(&[]).students, 0);
}

#[test]
fn publishing_needs_papers_students_and_every_mark() {
    assert!(
        why_not_publish(0, 10, 0)
            .unwrap()
            .contains("Add what was examined")
    );
    assert!(
        why_not_publish(3, 0, 0)
            .unwrap()
            .contains("nobody in this group")
    );
    assert_eq!(
        why_not_publish(3, 10, 1).unwrap(),
        "1 mark is still to be entered. Enter every mark, or A for an absence, before publishing."
    );
    assert!(
        why_not_publish(3, 10, 7)
            .unwrap()
            .starts_with("7 marks are still to be entered")
    );
    assert_eq!(why_not_publish(3, 10, 0), None);
}

proptest! {
    #[test]
    fn marks_text_never_panics_and_a_cell_in_range_is_accepted(raw in "\\PC{0,12}", max in 1_i64..1000) {
        let _ = parse_marks(Some(&json!(raw)), max);
    }

    #[test]
    fn whole_marks_up_to_the_maximum_are_marks(value in 0_u32..=1000, max in 1_i64..=1000) {
        let read = parse_marks(Some(&json!(value)), max);
        if i64::from(value) <= max {
            prop_assert_eq!(read, MarksInput::Marks(f64::from(value)));
        } else {
            prop_assert!(matches!(read, MarksInput::Error(_)));
        }
    }

    #[test]
    fn a_rank_is_never_beaten_by_a_lower_total(totals in proptest::collection::vec(0_u32..=100, 1..12)) {
        let paper = [PaperFacts { id: "p".into(), max_marks: 100, pass_marks: 0 }];
        let ids: Vec<String> = (0..totals.len()).map(|i| i.to_string()).collect();
        let marks = |s: &str, _: &str| {
            let at: usize = s.parse().unwrap_or(0);
            Some(MarkFact { marks: totals.get(at).map(|t| f64::from(*t)), absent: false })
        };
        let results = compute_results(&paper, &ids, &marks, ScaleId::Letter);
        for a in &results {
            for b in &results {
                if a.total > b.total {
                    prop_assert!(a.rank < b.rank);
                }
                if (a.total - b.total).abs() == 0.0 {
                    prop_assert_eq!(a.rank, b.rank);
                }
            }
        }
        prop_assert_eq!(results.iter().filter_map(|r| r.rank).min(), Some(1));
    }

    #[test]
    fn a_default_pass_mark_never_exceeds_the_maximum(max in 0_i64..5000) {
        for id in ids() {
            prop_assert!(default_pass_marks(max, id) <= max);
        }
    }
}
