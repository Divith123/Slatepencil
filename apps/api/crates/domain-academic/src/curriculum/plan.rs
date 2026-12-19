//! What a plan may hold.

use std::collections::HashSet;

/// The longest a plan may grow, so one save stays one reasonable request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyllabusLimits {
    /// Units in a plan.
    pub units: usize,
    /// Topics in a unit.
    pub topics_per_unit: usize,
    /// Topics in all.
    pub topics: usize,
    /// Lessons a topic may take.
    pub lessons: i64,
}

/// The limits.
pub const SYLLABUS_LIMITS: SyllabusLimits = SyllabusLimits {
    units: 40,
    topics_per_unit: 60,
    topics: 400,
    lessons: 200,
};

/// One topic of a plan as it is saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopicInput {
    /// Kept from the topic it continues; a new topic is given one. An empty one counts as none.
    pub lineage: Option<String>,
    /// The title.
    pub title: String,
    /// What a learner should be able to do after it.
    pub outcomes: String,
    /// The day it should have been taught by, `YYYY-MM-DD`.
    pub planned_by: Option<String>,
    /// How many lessons it is planned to take.
    pub lessons: i64,
}

/// One unit of a plan as it is saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitInput {
    /// The title.
    pub title: String,
    /// Its topics.
    pub topics: Vec<TopicInput>,
}

fn blank(text: &str) -> bool {
    text.trim_matches(domain_core::text::is_js_space).is_empty()
}

fn day_shaped(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| {
            if matches!(i, 4 | 7) {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        })
}

/// What is wrong with a plan before it is saved, in words for the person writing it. An empty list
/// means it can be saved; a plan with no topics can be saved as a draft but not published.
///
/// ```
/// use domain_academic::curriculum::{TopicInput, UnitInput, plan_problems};
///
/// let topic = TopicInput { lineage: None, title: " ".into(), outcomes: String::new(), planned_by: None, lessons: 3 };
/// let unit = UnitInput { title: "Fractions".into(), topics: vec![topic] };
/// assert_eq!(plan_problems(&[unit]), ["Unit 1, topic 1 needs a title."]);
/// ```
#[must_use]
pub fn plan_problems(units: &[UnitInput]) -> Vec<String> {
    let limits = SYLLABUS_LIMITS;
    let mut problems = Vec::new();
    if units.len() > limits.units {
        problems.push(format!("Keep it to {} units.", limits.units));
    }
    let mut count = 0_usize;
    let mut lineages: HashSet<&str> = HashSet::new();
    for (u, unit) in units.iter().enumerate() {
        let place = format!("Unit {}", u + 1);
        if blank(&unit.title) {
            problems.push(format!("{place} needs a title."));
        }
        if unit.topics.len() > limits.topics_per_unit {
            problems.push(format!(
                "{place} has more than {} topics.",
                limits.topics_per_unit
            ));
        }
        for (t, topic) in unit.topics.iter().enumerate() {
            count += 1;
            let at = format!("{place}, topic {}", t + 1);
            if blank(&topic.title) {
                problems.push(format!("{at} needs a title."));
            }
            if topic.lessons < 0 || topic.lessons > limits.lessons {
                problems.push(format!(
                    "{at}: lessons is a whole number up to {}.",
                    limits.lessons
                ));
            }
            if topic
                .planned_by
                .as_deref()
                .is_some_and(|day| !day_shaped(day))
            {
                problems.push(format!("{at}: the planned day is written as YYYY-MM-DD."));
            }
            if let Some(lineage) = topic.lineage.as_deref().filter(|l| !l.is_empty())
                && !lineages.insert(lineage)
            {
                problems.push(format!("{at} repeats another topic."));
            }
        }
    }
    if count > limits.topics {
        problems.push(format!("Keep it to {} topics in all.", limits.topics));
    }
    problems
}
