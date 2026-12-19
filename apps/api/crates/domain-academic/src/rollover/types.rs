//! What a rollover plan talks about: groups of students, where they go, and what becomes of them.

use serde::{Deserialize, Serialize};

/// A class and section that has students in it now. A student without a section has no
/// `section_id`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Unit {
    /// The class.
    pub class_id: String,
    /// Its name.
    pub class_name: String,
    /// The section, or `None` for students without one.
    pub section_id: Option<String>,
    /// The section's name, empty without one.
    pub section_name: String,
    /// How many students sit in it.
    pub students: i64,
}

/// Where a group of students goes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Destination {
    /// Up to a class (and a section of it).
    #[serde(rename_all = "camelCase")]
    Move {
        /// The class they go to.
        class_id: String,
        /// The section, or `None` for none.
        section_id: Option<String>,
    },
    /// Back to the same place.
    Repeat,
    /// Out of the institution as graduates.
    Graduate,
}

/// A student set aside from their group's plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Exception {
    /// Stays where they are.
    Repeat,
    /// Leaves the institution.
    Leave,
}

/// What the plan does with one student.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "camelCase")]
pub enum Outcome {
    /// Moves to another place.
    #[serde(rename_all = "camelCase")]
    Promoted {
        /// The class they go to.
        class_id: String,
        /// The section, or `None` for none.
        section_id: Option<String>,
    },
    /// Stays where they are.
    Repeated,
    /// Graduates.
    Graduated,
    /// Leaves.
    Left,
}

impl Outcome {
    /// The word the history keeps: `promoted`, `repeated`, `graduated` or `left`.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Promoted { .. } => "promoted",
            Self::Repeated => "repeated",
            Self::Graduated => "graduated",
            Self::Left => "left",
        }
    }
}

/// A section of a class.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SectionInfo {
    /// The section.
    pub id: String,
    /// Its name.
    pub name: String,
}

/// A class with its sections.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassInfo {
    /// The class.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Where it stands in the order students climb.
    pub position: i64,
    /// Its sections.
    pub sections: Vec<SectionInfo>,
}

/// The key a group is known by in a plan: `classId:sectionId`.
///
/// ```
/// use domain_academic::rollover::unit_key;
///
/// assert_eq!(unit_key("c1", Some("s1")), "c1:s1");
/// assert_eq!(unit_key("c1", None), "c1:");
/// ```
#[must_use]
pub fn unit_key(class_id: &str, section_id: Option<&str>) -> String {
    format!("{class_id}:{}", section_id.unwrap_or_default())
}

/// The label of a place, `Class 6 · A`.
///
/// ```
/// use domain_academic::rollover::place_label;
///
/// assert_eq!(place_label("Class 6", "A"), "Class 6 \u{b7} A");
/// assert_eq!(place_label("Class 6", ""), "Class 6");
/// ```
#[must_use]
pub fn place_label(class_name: &str, section_name: &str) -> String {
    if section_name.is_empty() {
        class_name.to_owned()
    } else {
        format!("{class_name} \u{b7} {section_name}")
    }
}
