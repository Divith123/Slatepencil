//! The results sheet of one exam, and a student's part of it as a family sees it.

use std::collections::BTreeMap;

use serde::Serialize;

use super::{MarkFact, StudentResult, Summary, wire};

/// A paper of an exam as the sheets list it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct SheetPaper {
    /// The paper.
    pub id: String,
    /// The subject.
    pub subject_id: String,
    /// The subject's name.
    pub subject_name: String,
    /// The subject's code.
    pub subject_code: String,
    /// The marks available.
    pub max_marks: i64,
    /// The marks that pass.
    pub pass_marks: i64,
    /// The day it is sat.
    pub exam_date: Option<String>,
}

/// One student's row of a results sheet.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct SheetRow {
    /// The result.
    #[serde(flatten)]
    pub result: StudentResult,
    /// The student's name.
    pub name: String,
    /// Their admission number.
    pub admission_number: Option<String>,
    /// Their section.
    pub section_name: Option<String>,
    /// What they have in each paper, by paper id; a paper with no entry has none here.
    pub marks: BTreeMap<String, MarkFact>,
}

/// The results of an exam.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ResultsSheet {
    /// The papers.
    pub papers: Vec<SheetPaper>,
    /// A row for each student.
    pub results: Vec<SheetRow>,
    /// The class at a glance.
    pub summary: Summary,
}

/// The few facts about an exam that go beside a student's result in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ExamBrief {
    /// The exam.
    pub id: String,
    /// The year it belongs to.
    pub year_id: String,
    /// Its name.
    pub name: String,
    /// First day.
    pub start_date: Option<String>,
    /// Last day.
    pub end_date: Option<String>,
    /// The grading scale.
    pub grade_scale: String,
}

/// One subject of a published result.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ChildSubject {
    /// The subject's name.
    pub subject: String,
    /// The marks available.
    pub max_marks: i64,
    /// The marks that pass.
    pub pass_marks: i64,
    /// The marks earned.
    #[serde(serialize_with = "wire::optional_number")]
    pub marks: Option<f64>,
    /// The student did not sit it.
    pub absent: bool,
}

/// One published exam as a family sees it: the student's marks, total, grade, verdict and place.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ChildExamResult {
    /// The exam.
    pub exam: ExamBrief,
    /// Each subject.
    pub subjects: Vec<ChildSubject>,
    /// Marks earned.
    #[serde(serialize_with = "wire::number")]
    pub total: f64,
    /// Marks available.
    pub max_total: i64,
    /// The share.
    #[serde(serialize_with = "wire::number")]
    pub percent: f64,
    /// The grade.
    pub grade: String,
    /// Null while a mark is still to come.
    pub passed: Option<bool>,
    /// The place in the group.
    pub rank: Option<i64>,
    /// How many in the group were given a place.
    pub ranked: i64,
    /// The subjects they did not pass.
    pub not_passed_in: Vec<String>,
}

/// A student's part of an exam's results, or nothing if they did not sit it.
///
/// ```
/// use domain_academic::exams::{ExamBrief, ResultsSheet, Summary, entry_of};
///
/// let brief = ExamBrief { id: "e".into(), year_id: "y".into(), name: "Term 1".into(),
///     start_date: None, end_date: None, grade_scale: "letter".into() };
/// let sheet = ResultsSheet { papers: vec![], results: vec![], summary: Summary {
///     students: 0, complete: 0, passed: 0, pass_rate: None, average: None, highest: None } };
/// assert!(entry_of(&brief, &sheet, "nobody").is_none());
/// ```
#[must_use]
pub fn entry_of(
    exam: &ExamBrief,
    sheet: &ResultsSheet,
    student_id: &str,
) -> Option<ChildExamResult> {
    let mine = sheet
        .results
        .iter()
        .find(|row| row.result.student_id == student_id)?;
    Some(ChildExamResult {
        exam: exam.clone(),
        subjects: sheet
            .papers
            .iter()
            .map(|paper| {
                let cell = mine.marks.get(&paper.id);
                ChildSubject {
                    subject: paper.subject_name.clone(),
                    max_marks: paper.max_marks,
                    pass_marks: paper.pass_marks,
                    marks: cell.and_then(|cell| cell.marks),
                    absent: cell.is_some_and(|cell| cell.absent),
                }
            })
            .collect(),
        total: mine.result.total,
        max_total: mine.result.max_total,
        percent: mine.result.percent,
        grade: mine.result.grade.clone(),
        passed: mine.result.passed,
        rank: mine.result.rank,
        ranked: sheet.summary.complete,
        not_passed_in: mine
            .result
            .failed
            .iter()
            .filter_map(|id| sheet.papers.iter().find(|paper| &paper.id == id))
            .map(|paper| paper.subject_name.clone())
            .collect(),
    })
}

/// All of a student's exams added together.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[cfg_attr(feature = "openapi", schema(as = ExamOverall))]
pub struct Overall {
    /// Marks over all of them.
    #[serde(serialize_with = "wire::number")]
    pub total: f64,
    /// Marks available over all of them.
    pub max_total: i64,
    /// The share they make.
    #[serde(serialize_with = "wire::number")]
    pub percent: f64,
}

/// All of a student's finished exams added together: marks over marks, and the share they make. It
/// is a plain sum, since how exams count towards a year is each institution's own rule. Nothing is
/// given for fewer than two exams, which would only repeat the one.
///
/// ```
/// use domain_academic::exams::overall_of;
///
/// assert!(overall_of(&[]).is_none());
/// ```
#[must_use]
pub fn overall_of(entries: &[ChildExamResult]) -> Option<Overall> {
    let done: Vec<&ChildExamResult> = entries
        .iter()
        .filter(|entry| entry.passed.is_some())
        .collect();
    if done.len() < 2 {
        return None;
    }
    let total = done.iter().fold(0.0, |sum, entry| sum + entry.total);
    let max_total: i64 = done.iter().map(|entry| entry.max_total).sum();
    #[allow(clippy::cast_precision_loss)] // at most a few thousand marks
    let percent = if max_total == 0 {
        0.0
    } else {
        ((total / max_total as f64) * 10000.0).round() / 100.0
    };
    Some(Overall {
        total: (total * 100.0).round() / 100.0,
        max_total,
        percent,
    })
}
