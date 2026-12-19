//! What a plan would do, without doing it: per group where it goes and how many go each way, the
//! totals and the warnings.

use std::collections::HashMap;

use domain_core::text::escape_braces;
use serde::{Deserialize, Serialize};

use super::{
    resolve::{Counts, Resolved, State, Totals},
    types::{Outcome, Unit, place_label, unit_key},
};

/// One group in a preview.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewUnit {
    /// The group.
    #[serde(flatten)]
    pub unit: Unit,
    /// `Class 6 · A`.
    pub label: String,
    /// Where its students go: `Class 7 · A, Stays`.
    pub goes_to: String,
    /// What becomes of them.
    pub counts: Counts,
}

/// What a plan would do, without doing it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Preview {
    /// The groups, in the order they are shown.
    pub units: Vec<PreviewUnit>,
    /// What becomes of everyone.
    pub totals: Totals,
    /// What the person should know before agreeing; none of it stops them.
    pub warnings: Vec<String>,
    /// What makes the plan impossible.
    pub problems: Vec<String>,
}

/// How many exams of the year that is ending are still drafts, and the year's name.
#[derive(Debug, Clone, Copy)]
pub struct Drafts<'a> {
    /// The year that is running.
    pub year_name: &'a str,
    /// How many of its exams are not published.
    pub count: i64,
}

fn push_unique(list: &mut Vec<String>, item: String) {
    if !list.contains(&item) {
        list.push(item);
    }
}

fn arrival(arriving: &mut Vec<(String, i64)>, section: &str) {
    match arriving.iter_mut().find(|(id, _)| id == section) {
        Some((_, count)) => *count += 1,
        None => arriving.push((section.to_owned(), 1)),
    }
}

/// What a plan does, counted.
#[derive(Default)]
struct Tally {
    counts: HashMap<String, Counts>,
    goes: HashMap<String, Vec<String>>,
    totals: Counts,
    arriving: Vec<(String, i64)>,
    without_section: i64,
}

fn tally(state: &State, resolved: &Resolved) -> Tally {
    let label = |class_id: &str, section_id: Option<&str>| {
        state
            .classes
            .iter()
            .find(|c| c.id == class_id)
            .map_or_default(|found| {
                let section = found
                    .sections
                    .iter()
                    .find(|s| Some(s.id.as_str()) == section_id)
                    .map_or("", |s| s.name.as_str());
                place_label(&found.name, section)
            })
    };
    let mut tally = Tally::default();
    for (sitter, outcome) in &resolved.results {
        let key = unit_key(&sitter.class_id, sitter.section_id.as_deref());
        tally.counts.entry(key.clone()).or_default().add(outcome);
        tally.totals.add(outcome);
        let place = match outcome {
            Outcome::Promoted {
                class_id,
                section_id,
            } => label(class_id, section_id.as_deref()),
            Outcome::Repeated => "Stays".to_owned(),
            Outcome::Graduated => "Graduates".to_owned(),
            Outcome::Left => "Leaves".to_owned(),
        };
        push_unique(tally.goes.entry(key).or_default(), place);
        let final_section = match outcome {
            Outcome::Promoted { section_id, .. } => section_id.as_deref(),
            Outcome::Repeated => sitter.section_id.as_deref(),
            _ => None,
        };
        if let Some(section) = final_section {
            arrival(&mut tally.arriving, section);
        }
        if matches!(
            outcome,
            Outcome::Promoted {
                section_id: None,
                ..
            }
        ) && sitter.section_id.is_some()
        {
            tally.without_section += 1;
        }
    }
    tally
}

/// What the person should know before agreeing: students whose section does not exist in their new
/// class, sections that would be over capacity, and exams of the closing year still in draft.
fn warnings(state: &State, tally: &Tally, drafts: Drafts<'_>) -> Vec<String> {
    let mut warnings = Vec::new();
    if tally.without_section > 0 {
        let who = if tally.without_section == 1 {
            "{person} has"
        } else {
            "{person.many} have"
        };
        warnings.push(format!(
            "{} {who} {{a section}} now that their new {{group}} does not have, so they will have none until it is set.",
            tally.without_section
        ));
    }
    for (section_id, count) in &tally.arriving {
        let Some(&places) = state.capacities.get(section_id) else {
            continue;
        };
        if *count > places {
            let owner = state
                .classes
                .iter()
                .find(|c| c.sections.iter().any(|s| &s.id == section_id));
            let section = owner
                .and_then(|o| o.sections.iter().find(|s| &s.id == section_id))
                .map_or("", |s| s.name.as_str());
            warnings.push(format!(
                "{} would have {count} {{person.many}} for {places} places.",
                escape_braces(&place_label(owner.map_or("", |o| o.name.as_str()), section))
            ));
        }
    }
    if drafts.count > 0 {
        let (noun, verb) = if drafts.count == 1 {
            ("exam in", "is")
        } else {
            ("exams in", "are")
        };
        warnings.push(format!(
            "{} {noun} {} {verb} not published. {} will be closed, so their marks can only be finished after reopening it.",
            drafts.count, drafts.year_name, drafts.year_name
        ));
    }
    warnings
}

/// What the plan would do: per group where it goes and how many go each way, the totals, and the
/// warnings (students whose section does not exist in their new class, sections that would be over
/// capacity, exams of the closing year still in draft).
#[must_use]
pub fn preview(state: &State, resolved: &Resolved, drafts: Drafts<'_>) -> Preview {
    let tally = tally(state, resolved);
    let warnings = warnings(state, &tally, drafts);
    Preview {
        units: resolved
            .units
            .iter()
            .map(|(key, unit)| PreviewUnit {
                unit: unit.clone(),
                label: place_label(&unit.class_name, &unit.section_name),
                goes_to: tally.goes.get(key).map_or_default(|g| g.join(", ")),
                counts: tally.counts.get(key).copied().unwrap_or_default(),
            })
            .collect(),
        totals: Totals {
            counts: tally.totals,
            students: tally.totals.students(),
        },
        warnings,
        problems: resolved.problems.clone(),
    }
}
