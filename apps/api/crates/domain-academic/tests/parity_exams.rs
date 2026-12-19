//! A/B parity: the exam rules against `legacy/src/exams/{grading,marks-input,results,child-result}.ts`,
//! run on 600 seeded inputs (floating point at epsilon 0: the same operations in the same order).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::cast_possible_wrap
)]

use std::collections::{BTreeMap, HashMap};

use domain_academic::exams::{
    ExamBrief, MarkFact, MarksInput, PaperFacts, ResultsSheet, ScaleId, SheetPaper, SheetRow,
    all_scales, compute_results, default_pass_marks, default_pass_percent, default_scale, entry_of,
    grade_of, overall_of, parse_marks, summarise, why_not_publish,
};
use domain_academic::report_cards::card_percent;
use serde_json::{Value, json};

fn scale(v: &Value) -> ScaleId {
    ScaleId::parse(v.as_str().unwrap()).unwrap()
}

fn papers(v: &Value) -> Vec<PaperFacts> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|p| PaperFacts {
            id: p["id"].as_str().unwrap().to_owned(),
            max_marks: p["maxMarks"].as_i64().unwrap(),
            pass_marks: p["passMarks"].as_i64().unwrap(),
        })
        .collect()
}

fn ids(v: &Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap().to_owned())
        .collect()
}

fn cells(v: &Value) -> HashMap<String, MarkFact> {
    v.as_object()
        .unwrap()
        .iter()
        .map(|(k, c)| (k.clone(), serde_json::from_value(c.clone()).unwrap()))
        .collect()
}

fn results_op(i: &Value) -> Value {
    let list = papers(&i["papers"]);
    let students = ids(&i["students"]);
    let marks = cells(&i["marks"]);
    let found = |s: &str, p: &str| marks.get(&format!("{s}:{p}")).copied();
    let computed = compute_results(&list, &students, &found, scale(&i["scale"]));
    let entered = marks
        .keys()
        .filter(|k| {
            let (s, p) = k.split_once(':').unwrap();
            students.iter().any(|x| x == s) && list.iter().any(|x| x.id == p)
        })
        .count() as i64;
    let missing = list.len() as i64 * students.len() as i64 - entered;
    json!({
        "results": computed,
        "summary": summarise(&computed),
        "why": why_not_publish(list.len() as i64, students.len() as i64, missing),
    })
}

fn entries_op(i: &Value) -> Value {
    let students = ids(&i["students"]);
    let mut entries = Vec::new();
    for sheet in i["sheets"].as_array().unwrap() {
        let list = papers(&sheet["papers"]);
        let marks = cells(&sheet["marks"]);
        let found = |s: &str, p: &str| marks.get(&format!("{s}:{p}")).copied();
        let computed = compute_results(&list, &students, &found, scale(&sheet["scale"]));
        let built = ResultsSheet {
            papers: sheet["papers"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| SheetPaper {
                    id: p["id"].as_str().unwrap().to_owned(),
                    subject_id: String::new(),
                    subject_name: p["subjectName"].as_str().unwrap().to_owned(),
                    subject_code: String::new(),
                    max_marks: p["maxMarks"].as_i64().unwrap(),
                    pass_marks: p["passMarks"].as_i64().unwrap(),
                    exam_date: None,
                })
                .collect(),
            summary: summarise(&computed),
            results: computed
                .into_iter()
                .map(|result| {
                    let own: BTreeMap<String, MarkFact> = list
                        .iter()
                        .filter_map(|p| {
                            marks
                                .get(&format!("{}:{}", result.student_id, p.id))
                                .map(|c| (p.id.clone(), *c))
                        })
                        .collect();
                    SheetRow {
                        result,
                        name: String::new(),
                        admission_number: None,
                        section_name: None,
                        marks: own,
                    }
                })
                .collect(),
        };
        let brief = ExamBrief {
            id: sheet["exam"].as_str().unwrap().to_owned(),
            year_id: "y1".into(),
            name: format!("Exam {}", sheet["exam"].as_str().unwrap()),
            start_date: None,
            end_date: None,
            grade_scale: sheet["scale"].as_str().unwrap().to_owned(),
        };
        entries.extend(entry_of(&brief, &built, i["student"].as_str().unwrap()));
    }
    json!({
        "overall": overall_of(&entries),
        "cardPercent": card_percent(&entries),
        "entries": entries,
    })
}

fn parse_op(i: &Value) -> Value {
    match parse_marks(i.get("raw"), i["max"].as_i64().unwrap()) {
        MarksInput::Marks(value) => json!({"kind": "marks", "value": value}),
        MarksInput::Absent => json!({"kind": "absent"}),
        MarksInput::Clear => json!({"kind": "clear"}),
        MarksInput::Error(message) => json!({"kind": "error", "message": message}),
    }
}

#[test]
fn grades_marks_results_and_entries_follow_the_legacy() {
    parity_kit::run("exams_rules", 0.0, |i| match i["op"].as_str().unwrap() {
        "grade" => {
            let (grade, points) = grade_of(i["percent"].as_f64().unwrap(), scale(&i["scale"]));
            json!({"grade": grade, "points": points})
        }
        "defaults" => {
            let chosen = scale(&i["scale"]);
            json!({
                "scale": default_scale(i["kind"].as_str().unwrap(), i["country"].as_str().unwrap()),
                "pass": default_pass_marks(i["max"].as_i64().unwrap(), chosen),
                "percent": default_pass_percent(chosen),
            })
        }
        "scales" => serde_json::to_value(all_scales()).unwrap(),
        "parse" => parse_op(i),
        "results" => results_op(i),
        _ => entries_op(i),
    })
    .unwrap();
}
