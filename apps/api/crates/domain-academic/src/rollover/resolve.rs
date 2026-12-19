//! Applying a plan to the students on the register, and saying what it would do.

use std::collections::{HashMap, HashSet};

use domain_core::text::escape_braces;
use serde::{Deserialize, Serialize};

use super::{
    plan::{RawPlan, locale_order, result_of},
    types::{ClassInfo, Destination, Outcome, Unit, place_label, unit_key},
};

/// A student on the register now who sits in a class.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sitter {
    /// The student.
    pub id: String,
    /// Their name.
    pub name: String,
    /// Their class.
    pub class_id: String,
    /// Their section, or `None`.
    pub section_id: Option<String>,
}

/// Everything a plan is checked against.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    /// The classes, in the order they are shown.
    pub classes: Vec<ClassInfo>,
    /// The places of the sections that have a capacity, by section id.
    pub capacities: HashMap<String, i64>,
    /// The students, in id order.
    pub sitters: Vec<Sitter>,
}

/// The four things that can become of a student, counted.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counts {
    /// Moved to another place.
    pub promoted: i64,
    /// Stayed.
    pub repeated: i64,
    /// Graduated.
    pub graduated: i64,
    /// Left.
    pub left: i64,
}

impl Counts {
    /// Counts one more student with this outcome.
    pub fn add(&mut self, outcome: &Outcome) {
        match outcome {
            Outcome::Promoted { .. } => self.promoted += 1,
            Outcome::Repeated => self.repeated += 1,
            Outcome::Graduated => self.graduated += 1,
            Outcome::Left => self.left += 1,
        }
    }

    /// Everyone counted.
    #[must_use]
    pub const fn students(&self) -> i64 {
        self.promoted + self.repeated + self.graduated + self.left
    }
}

/// What becomes of everyone, and how many that is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Totals {
    /// Each outcome, counted.
    #[serde(flatten)]
    pub counts: Counts,
    /// Everyone counted.
    pub students: i64,
}

/// A plan applied to the register.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    /// What makes the plan impossible; nothing is done while there are any.
    pub problems: Vec<String>,
    /// The groups, in the order they are shown, by [`unit_key`].
    pub units: Vec<(String, Unit)>,
    /// What becomes of each student, in id order. Empty while there are problems.
    pub results: Vec<(Sitter, Outcome)>,
}

/// The groups of students, counted, in the order they are shown.
#[must_use]
pub fn units_of(sitters: &[Sitter], classes: &[ClassInfo]) -> Vec<Unit> {
    let mut counted: Vec<Unit> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for sitter in sitters {
        let key = unit_key(&sitter.class_id, sitter.section_id.as_deref());
        if let Some(&at) = index.get(&key) {
            if let Some(unit) = counted.get_mut(at) {
                unit.students += 1;
            }
            continue;
        }
        let group = classes.iter().find(|c| c.id == sitter.class_id);
        let section_name = group
            .and_then(|g| {
                g.sections
                    .iter()
                    .find(|s| Some(&s.id) == sitter.section_id.as_ref())
            })
            .map_or_default(|s| s.name.clone());
        index.insert(key, counted.len());
        counted.push(Unit {
            class_id: sitter.class_id.clone(),
            class_name: group.map_or_default(|g| g.name.clone()),
            section_id: sitter.section_id.clone(),
            section_name,
            students: 1,
        });
    }
    let order = |class_id: &str| classes.iter().position(|c| c.id == class_id).unwrap_or(0);
    counted.sort_by(|a, b| {
        order(&a.class_id)
            .cmp(&order(&b.class_id))
            .then_with(|| locale_order(&a.section_name, &b.section_name))
    });
    counted
}

/// Applies the plan to the students: what each is told to do, or what is wrong with the plan.
///
/// A group the plan does not name, a place that does not exist, a group the plan names that has
/// nobody in it now, and a student set aside who is not on the register are each a problem, said
/// once however often they occur.
#[must_use]
pub fn resolve(state: &State, plan: &RawPlan) -> Resolved {
    let units: Vec<(String, Unit)> = units_of(&state.sitters, &state.classes)
        .into_iter()
        .map(|unit| (unit_key(&unit.class_id, unit.section_id.as_deref()), unit))
        .collect();
    let mut problems: Vec<String> = Vec::new();
    for (key, unit) in &units {
        let label = escape_braces(&place_label(&unit.class_name, &unit.section_name));
        let Some(destination) = plan.moves.get(key) else {
            problems.push(format!("Choose where {label} goes."));
            continue;
        };
        let Destination::Move {
            class_id,
            section_id,
        } = destination
        else {
            continue;
        };
        match state.classes.iter().find(|c| &c.id == class_id) {
            None => problems.push(format!(
                "{label} is sent to {{a group}} that does not exist."
            )),
            Some(place) => {
                if section_id
                    .as_ref()
                    .is_some_and(|wanted| !place.sections.iter().any(|s| &s.id == wanted))
                {
                    problems.push(format!(
                        "{label} is sent to {{a section}} that is not in {}.",
                        escape_braces(&place.name)
                    ));
                }
            }
        }
    }
    let known_units: HashSet<&String> = units.iter().map(|(key, _)| key).collect();
    let mut moved: Vec<&String> = plan.moves.keys().collect();
    moved.sort();
    for key in moved {
        if !known_units.contains(key) {
            problems.push(
                "{A group} in the plan has no {person.many} in it now. Reload and try again."
                    .to_owned(),
            );
        }
    }
    let known: HashSet<&String> = state.sitters.iter().map(|s| &s.id).collect();
    if plan.exceptions.keys().any(|id| !known.contains(id)) {
        problems
            .push("{A person} set aside is not on the register as a current {person}.".to_owned());
    }

    let mut results = Vec::new();
    if problems.is_empty() {
        for sitter in &state.sitters {
            let key = unit_key(&sitter.class_id, sitter.section_id.as_deref());
            let destination = plan.moves.get(&key).cloned().unwrap_or(Destination::Repeat);
            let outcome = result_of(
                &sitter.class_id,
                sitter.section_id.as_deref(),
                &destination,
                plan.exceptions.get(&sitter.id).copied(),
            );
            results.push((sitter.clone(), outcome));
        }
    }
    let mut seen = HashSet::new();
    problems.retain(|p| seen.insert(p.clone()));
    Resolved {
        problems,
        units,
        results,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rollover::{Drafts, SectionInfo, preview};

    fn state() -> State {
        let section = |id: &str, name: &str| SectionInfo {
            id: id.into(),
            name: name.into(),
        };
        let sitter = |id: &str, class: &str, section: Option<&str>| Sitter {
            id: id.into(),
            name: id.into(),
            class_id: class.into(),
            section_id: section.map(str::to_owned),
        };
        State {
            classes: vec![
                ClassInfo {
                    id: "c5".into(),
                    name: "Class 5".into(),
                    position: 5,
                    sections: vec![section("5a", "A")],
                },
                ClassInfo {
                    id: "c6".into(),
                    name: "Class 6".into(),
                    position: 6,
                    sections: vec![section("6a", "A")],
                },
            ],
            capacities: HashMap::from([("6a".to_owned(), 1)]),
            sitters: vec![
                sitter("s1", "c5", Some("5a")),
                sitter("s2", "c5", Some("5a")),
                sitter("s3", "c6", None),
            ],
        }
    }

    #[test]
    fn an_incomplete_plan_lists_each_problem_once_and_moves_nobody() {
        let resolved = resolve(&state(), &RawPlan::default());
        assert_eq!(
            resolved.problems,
            [
                "Choose where Class 5 \u{b7} A goes.",
                "Choose where Class 6 goes."
            ]
        );
        assert_eq!(resolved.results.len(), 0);
    }

    #[test]
    fn the_preview_counts_each_group_and_warns_of_a_crowded_section() {
        let plan = RawPlan {
            moves: HashMap::from([
                (
                    "c5:5a".to_owned(),
                    Destination::Move {
                        class_id: "c6".into(),
                        section_id: Some("6a".into()),
                    },
                ),
                ("c6:".to_owned(), Destination::Graduate),
            ]),
            exceptions: HashMap::new(),
        };
        let state = state();
        let shown = preview(
            &state,
            &resolve(&state, &plan),
            Drafts {
                year_name: "2025-26",
                count: 2,
            },
        );
        assert_eq!(shown.totals.counts.promoted, 2);
        assert_eq!(shown.totals.counts.graduated, 1);
        assert_eq!(shown.totals.students, 3);
        assert_eq!(shown.units[0].goes_to, "Class 6 \u{b7} A");
        assert_eq!(
            shown.warnings,
            [
                "Class 6 \u{b7} A would have 2 {person.many} for 1 places.",
                "2 exams in 2025-26 are not published. 2025-26 will be closed, so their marks can only be finished after reopening it."
            ]
        );
    }
}
