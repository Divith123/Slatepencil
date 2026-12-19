//! A student's result in an exam, worked out from their marks, and the class at a glance.
//!
//! Nothing here is stored: results are always the marks, read again, so they cannot disagree with
//! them. The legacy computes in floating point (`Math.round(x * 100) / 100`); the same operations are
//! done here in the same order, and the parity test holds them to the legacy at epsilon 0.

use serde::{Deserialize, Serialize};

use super::{ScaleId, grade_of, wire};

/// What a paper carries and what passes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaperFacts {
    /// The paper.
    pub id: String,
    /// The marks available.
    pub max_marks: i64,
    /// The marks that pass.
    pub pass_marks: i64,
}

/// One cell of the marks sheet: marks, or absent. A student with no entry for a paper has none here.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct MarkFact {
    /// The marks, or `null` for an absence.
    #[serde(serialize_with = "wire::optional_number")]
    pub marks: Option<f64>,
    /// The student did not sit the paper.
    pub absent: bool,
}

/// One student's result.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct StudentResult {
    /// The student.
    pub student_id: String,
    /// Every paper has marks or an absence recorded. Rank and pass are only decided for these.
    pub complete: bool,
    /// Papers still blank.
    pub missing: i64,
    /// The marks earned.
    #[serde(serialize_with = "wire::number")]
    pub total: f64,
    /// The marks available.
    pub max_total: i64,
    /// `total` as a share of `max_total`.
    #[serde(serialize_with = "wire::number")]
    pub percent: f64,
    /// The grade, or empty while incomplete or on a scale without grades.
    pub grade: String,
    /// What the grade is worth.
    #[serde(serialize_with = "wire::number")]
    pub points: f64,
    /// Papers they failed: below the pass mark, or absent.
    pub failed: Vec<String>,
    /// True or false once complete; null while marks are still missing.
    pub passed: Option<bool>,
    /// 1 for the top, with ties sharing a rank and the next rank skipped; null while incomplete.
    pub rank: Option<i64>,
}

/// Rounds to hundredths as `Math.round(value * 100) / 100` does for a value that is not negative.
fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn result_of(
    papers: &[PaperFacts],
    max_total: i64,
    student_id: &str,
    marks_of: &dyn Fn(&str, &str) -> Option<MarkFact>,
    scale: ScaleId,
) -> StudentResult {
    let mut total = 0.0_f64;
    let mut missing = 0_i64;
    let mut failed = Vec::new();
    for paper in papers {
        let cell = match marks_of(student_id, &paper.id) {
            Some(cell) if cell.marks.is_some() || cell.absent => cell,
            _ => {
                missing += 1;
                continue;
            }
        };
        if cell.absent {
            failed.push(paper.id.clone());
            continue;
        }
        let earned = cell.marks.unwrap_or(0.0);
        total += earned;
        #[allow(clippy::cast_precision_loss)] // a pass mark is at most 1000
        if earned < paper.pass_marks as f64 {
            failed.push(paper.id.clone());
        }
    }
    #[allow(clippy::cast_precision_loss)] // a total is at most 1000 marks a paper
    let percent = if max_total == 0 {
        0.0
    } else {
        round2((total / max_total as f64) * 100.0)
    };
    let complete = !papers.is_empty() && missing == 0;
    let (grade, points) = if complete {
        grade_of(percent, scale)
    } else {
        ("", 0.0)
    };
    StudentResult {
        student_id: student_id.to_owned(),
        complete,
        missing,
        total: round2(total),
        max_total,
        percent,
        grade: grade.to_owned(),
        points,
        passed: complete.then_some(failed.is_empty()),
        failed,
        rank: None,
    }
}

/// Works out each student's result from their marks. An absence counts as nothing earned and is a
/// failure in that paper. A student with a paper still blank is incomplete: they get a running total
/// but no grade-based verdict and no rank, because a rank over unfinished marks would only be wrong
/// later. Ranks are competition ranks among those who are done: 1, 2, 2, 4.
///
/// ```
/// use domain_academic::exams::{MarkFact, PaperFacts, ScaleId, compute_results};
///
/// let papers = [PaperFacts { id: "p".into(), max_marks: 100, pass_marks: 40 }];
/// let ids = ["a".to_owned(), "b".to_owned()];
/// let marks = |student: &str, _: &str| {
///     Some(MarkFact { marks: Some(if student == "a" { 90.0 } else { 30.0 }), absent: false })
/// };
/// let results = compute_results(&papers, &ids, &marks, ScaleId::Letter);
/// assert_eq!((results[0].rank, results[0].grade.as_str()), (Some(1), "A+"));
/// assert_eq!((results[1].rank, results[1].passed), (Some(2), Some(false)));
/// ```
#[must_use]
pub fn compute_results(
    papers: &[PaperFacts],
    student_ids: &[String],
    marks_of: &dyn Fn(&str, &str) -> Option<MarkFact>,
    scale: ScaleId,
) -> Vec<StudentResult> {
    let max_total: i64 = papers.iter().map(|paper| paper.max_marks).sum();
    let mut results: Vec<StudentResult> = student_ids
        .iter()
        .map(|id| result_of(papers, max_total, id, marks_of, scale))
        .collect();

    let mut done: Vec<(usize, f64)> = results
        .iter()
        .enumerate()
        .filter(|(_, result)| result.complete)
        .map(|(at, result)| (at, result.total))
        .collect();
    done.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut rank = 0_i64;
    let mut previous: Option<f64> = None;
    for (place, (at, total)) in done.into_iter().enumerate() {
        if previous.is_none_or(|last| total.total_cmp(&last).is_ne()) {
            rank = i64::try_from(place).unwrap_or(i64::MAX) + 1;
        }
        previous = Some(total);
        if let Some(result) = results.get_mut(at) {
            result.rank = Some(rank);
        }
    }
    results
}

/// The class at a glance, over the students whose marks are complete.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[cfg_attr(feature = "openapi", schema(as = ExamSummary))]
pub struct Summary {
    /// Students in all.
    pub students: i64,
    /// Those whose marks are complete.
    pub complete: i64,
    /// Those of them who passed.
    pub passed: i64,
    /// Of those complete, the share who passed, 0 to 100.
    #[serde(serialize_with = "wire::optional_number")]
    pub pass_rate: Option<f64>,
    /// The mean percentage of those complete.
    #[serde(serialize_with = "wire::optional_number")]
    pub average: Option<f64>,
    /// The best percentage of those complete.
    #[serde(serialize_with = "wire::optional_number")]
    pub highest: Option<f64>,
}

/// The class at a glance.
///
/// ```
/// use domain_academic::exams::{MarkFact, PaperFacts, ScaleId, compute_results, summarise};
///
/// let papers = [PaperFacts { id: "p".into(), max_marks: 10, pass_marks: 4 }];
/// let ids = ["a".to_owned()];
/// let marks = |_: &str, _: &str| Some(MarkFact { marks: Some(5.0), absent: false });
/// let summary = summarise(&compute_results(&papers, &ids, &marks, ScaleId::Letter));
/// assert_eq!((summary.complete, summary.passed, summary.average), (1, 1, Some(50.0)));
/// ```
#[must_use]
pub fn summarise(results: &[StudentResult]) -> Summary {
    let done: Vec<&StudentResult> = results.iter().filter(|result| result.complete).collect();
    let passed = done
        .iter()
        .filter(|result| result.passed == Some(true))
        .count();
    let count = i64::try_from(done.len()).unwrap_or(i64::MAX);
    #[allow(clippy::cast_precision_loss)] // at most a class of students
    let (share, mean) = if done.is_empty() {
        (None, None)
    } else {
        (
            Some(round2((passed as f64 / done.len() as f64) * 100.0)),
            Some(round2(
                done.iter().fold(0.0, |sum, result| sum + result.percent) / done.len() as f64,
            )),
        )
    };
    Summary {
        students: i64::try_from(results.len()).unwrap_or(i64::MAX),
        complete: count,
        passed: i64::try_from(passed).unwrap_or(i64::MAX),
        pass_rate: share,
        average: mean,
        highest: done.iter().map(|result| result.percent).reduce(f64::max),
    }
}

/// Why results cannot be published yet, or `None` when they can.
///
/// ```
/// use domain_academic::exams::why_not_publish;
///
/// assert_eq!(why_not_publish(0, 5, 0).as_deref(), Some("Add what was examined first."));
/// assert!(why_not_publish(2, 5, 1).unwrap().starts_with("1 mark is still to be entered."));
/// assert_eq!(why_not_publish(2, 5, 0), None);
/// ```
#[must_use]
pub fn why_not_publish(papers: i64, students: i64, missing: i64) -> Option<String> {
    if papers == 0 {
        return Some("Add what was examined first.".to_owned());
    }
    if students == 0 {
        return Some("There is nobody in this group to publish results for.".to_owned());
    }
    (missing > 0).then(|| {
        format!(
            "{missing} {} still to be entered. Enter every mark, or A for an absence, before publishing.",
            if missing == 1 { "mark is" } else { "marks are" }
        )
    })
}
