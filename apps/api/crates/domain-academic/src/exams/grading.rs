//! How a percentage becomes a grade. Institutions grade differently, so an exam names one of these
//! scales. Each lists its bands from the top: the first band whose floor the percentage reaches
//! gives the grade and its points. A scale with no bands (`percent`) gives no grade at all.

use serde::Serialize;

use super::wire;

/// One band of a scale.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[cfg_attr(feature = "openapi", schema(as = GradeBand))]
pub struct Band {
    /// The lowest percentage that earns this grade.
    pub from: i32,
    /// The grade.
    pub grade: &'static str,
    /// What the grade is worth in a grade-point average; 0 for a failing grade.
    #[serde(serialize_with = "wire::number")]
    pub points: f64,
}

/// A grading scale.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[cfg_attr(feature = "openapi", schema(as = GradingScale))]
pub struct Scale {
    /// Its name in a request: `letter`, `points10`, `gpa4` or `percent`.
    pub id: ScaleId,
    /// What a person is shown.
    pub label: &'static str,
    /// The bands, from the top.
    pub bands: &'static [Band],
    /// The highest points a grade can earn, for showing "3.7 out of 4".
    #[serde(serialize_with = "wire::number")]
    pub top_points: f64,
}

/// The name of a scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub enum ScaleId {
    /// Letter grades, A+ to F.
    #[serde(rename = "letter")]
    Letter,
    /// The Indian 10-point scale.
    #[serde(rename = "points10")]
    Points10,
    /// Grade points out of 4.
    #[serde(rename = "gpa4")]
    Gpa4,
    /// A percentage and no grade.
    #[serde(rename = "percent")]
    Percent,
}

impl ScaleId {
    /// The name as a request and the database write it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Letter => "letter",
            Self::Points10 => "points10",
            Self::Gpa4 => "gpa4",
            Self::Percent => "percent",
        }
    }

    /// The scale a name stands for, or `None` for any other text (`constructor` included).
    ///
    /// ```
    /// use domain_academic::exams::ScaleId;
    ///
    /// assert_eq!(ScaleId::parse("gpa4"), Some(ScaleId::Gpa4));
    /// assert_eq!(ScaleId::parse("constructor"), None);
    /// ```
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        ALL.iter().copied().find(|id| id.as_str() == text)
    }
}

const fn band(from: i32, grade: &'static str, points: f64) -> Band {
    Band {
        from,
        grade,
        points,
    }
}

const ALL: [ScaleId; 4] = [
    ScaleId::Letter,
    ScaleId::Points10,
    ScaleId::Gpa4,
    ScaleId::Percent,
];

const LETTER: Scale = Scale {
    id: ScaleId::Letter,
    label: "Letter grades (A+ to F)",
    top_points: 0.0,
    bands: &[
        band(90, "A+", 0.0),
        band(80, "A", 0.0),
        band(70, "B+", 0.0),
        band(60, "B", 0.0),
        band(50, "C", 0.0),
        band(40, "D", 0.0),
        band(0, "F", 0.0),
    ],
};

const POINTS10: Scale = Scale {
    id: ScaleId::Points10,
    label: "10-point grades (A1 to E)",
    top_points: 10.0,
    bands: &[
        band(91, "A1", 10.0),
        band(81, "A2", 9.0),
        band(71, "B1", 8.0),
        band(61, "B2", 7.0),
        band(51, "C1", 6.0),
        band(41, "C2", 5.0),
        band(33, "D", 4.0),
        band(0, "E", 0.0),
    ],
};

const GPA4: Scale = Scale {
    id: ScaleId::Gpa4,
    label: "Grade point average (A to F, out of 4)",
    top_points: 4.0,
    bands: &[
        band(93, "A", 4.0),
        band(90, "A-", 3.7),
        band(87, "B+", 3.3),
        band(83, "B", 3.0),
        band(80, "B-", 2.7),
        band(77, "C+", 2.3),
        band(73, "C", 2.0),
        band(70, "C-", 1.7),
        band(67, "D+", 1.3),
        band(60, "D", 1.0),
        band(0, "F", 0.0),
    ],
};

const PERCENT: Scale = Scale {
    id: ScaleId::Percent,
    label: "Percentage only",
    top_points: 0.0,
    bands: &[],
};

static SCALES: [Scale; 4] = [LETTER, POINTS10, GPA4, PERCENT];

/// The scales to offer, in the order to show them.
///
/// ```
/// use domain_academic::exams::all_scales;
///
/// assert_eq!(all_scales().len(), 4);
/// ```
#[must_use]
pub fn all_scales() -> &'static [Scale] {
    &SCALES
}

/// The scale called `id`.
#[must_use]
pub const fn scale_of(id: ScaleId) -> &'static Scale {
    match id {
        ScaleId::Letter => &LETTER,
        ScaleId::Points10 => &POINTS10,
        ScaleId::Gpa4 => &GPA4,
        ScaleId::Percent => &PERCENT,
    }
}

/// The grading an institution most likely uses, until it says otherwise: grade points out of 4 in
/// North America, the 10-point scale for degree-awarding places in India, letters elsewhere.
///
/// ```
/// use domain_academic::exams::{ScaleId, default_scale};
///
/// assert_eq!(default_scale("school", "us"), ScaleId::Gpa4);
/// assert_eq!(default_scale("college", "IN"), ScaleId::Points10);
/// assert_eq!(default_scale("school", "IN"), ScaleId::Letter);
/// ```
#[must_use]
pub fn default_scale(kind: &str, country: &str) -> ScaleId {
    let code = country.to_uppercase();
    if code == "US" || code == "CA" {
        return ScaleId::Gpa4;
    }
    if code == "IN" && (kind == "college" || kind == "university") {
        return ScaleId::Points10;
    }
    ScaleId::Letter
}

/// The grade and points a percentage earns on a scale; no grade for a scale without bands.
///
/// ```
/// use domain_academic::exams::{ScaleId, grade_of};
///
/// assert_eq!(grade_of(90.0, ScaleId::Letter), ("A+", 0.0));
/// assert_eq!(grade_of(89.99, ScaleId::Gpa4), ("B+", 3.3));
/// assert_eq!(grade_of(70.0, ScaleId::Percent), ("", 0.0));
/// ```
#[must_use]
pub fn grade_of(percent: f64, scale: ScaleId) -> (&'static str, f64) {
    scale_of(scale)
        .bands
        .iter()
        .find(|candidate| percent >= f64::from(candidate.from))
        .map_or(("", 0.0), |band| (band.grade, band.points))
}

/// The share of a paper that usually passes it on a scale, as a percentage: 33 on the Indian
/// 10-point scale, 60 where grades run out of 4 (a D is the lowest pass), 40 for letter grades.
///
/// ```
/// use domain_academic::exams::{ScaleId, default_pass_percent};
///
/// assert_eq!(default_pass_percent(ScaleId::Points10), 33);
/// ```
#[must_use]
pub const fn default_pass_percent(scale: ScaleId) -> i64 {
    match scale {
        ScaleId::Points10 => 33,
        ScaleId::Gpa4 => 60,
        ScaleId::Letter | ScaleId::Percent => 40,
    }
}

/// The pass mark for a paper of `max_marks`, rounded up so it never passes anyone short of the share.
///
/// ```
/// use domain_academic::exams::{ScaleId, default_pass_marks};
///
/// assert_eq!(default_pass_marks(100, ScaleId::Letter), 40);
/// assert_eq!(default_pass_marks(7, ScaleId::Points10), 3);
/// ```
#[must_use]
pub const fn default_pass_marks(max_marks: i64, scale: ScaleId) -> i64 {
    let scaled = max_marks * default_pass_percent(scale);
    (scaled + 99).div_euclid(100)
}
