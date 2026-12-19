//! The classes import's row reader and planner (`class-rows.ts`, `planClasses`). They live beside
//! the importer, not in a domain crate, because they lean on the class rules of `domain-academic`.
//! `tests/parity/people/bulk_rows.rs` holds them to the legacy on seeded rows.

use domain_academic::classes::{
    CAPACITY_MAX, CLASS_NAME_MAX, SECTION_NAME_MAX, SECTIONS_PER_CLASS_MAX, STAGES, parse_stage,
};
use domain_core::{
    names::{parse_names, split_names},
    text::{cut_utf16, escape_braces, js_number},
};
use domain_operations::{bulk::RowProblem, js};
use serde::Serialize;
use serde_json::Value;

/// The most classes in one file.
pub const CLASSES_MAX_ROWS: usize = 500;

/// A section a row names, with the places it holds when the row says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SectionWish {
    /// The section's name.
    pub name: String,
    /// Places, or no limit.
    pub capacity: Option<i64>,
}

/// One class of the file, with the sections it names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ParsedClassRow {
    /// The row's line.
    pub line: i64,
    /// The class's name.
    pub name: String,
    /// Its stage, if the row gives one.
    pub stage: Option<&'static str>,
    /// The sections, in order.
    pub sections: Vec<SectionWish>,
}

fn stage_word(typed: &str) -> Option<&'static str> {
    Some(match typed {
        "pre primary" | "preprimary" | "nursery" | "kindergarten" | "pre school" => "pre-primary",
        "primary" | "elementary" => "primary",
        "middle" | "middle school" | "upper primary" | "junior" => "middle",
        "secondary" | "high school" => "secondary",
        "senior secondary" | "higher secondary" | "senior" | "junior college" | "intermediate" => {
            "senior-secondary"
        }
        _ => return None,
    })
}

/// A stage as a person writes it: `Some(None)` blank, `Some(Some(stage))`, `None` when it is none.
#[allow(clippy::option_option)] // blank and unreadable are different answers
fn read_stage(text: &str) -> Option<Option<&'static str>> {
    let typed = domain_operations::bulk::loose_words(text);
    if typed.is_empty() {
        return Some(None);
    }
    if let Some(word) = stage_word(&typed) {
        return Some(Some(word));
    }
    parse_stage(&Value::String(typed.replace(' ', "-")))
        .map(|stage| stage.map(domain_academic::classes::Stage::as_str))
}

/// Places in a section: `Some(None)` blank, a whole number from 1, or `None` when it is neither.
#[allow(clippy::option_option)] // blank and unreadable are different answers
fn read_capacity(text: &str) -> Option<Option<i64>> {
    let typed = js::trim(text);
    if typed.is_empty() {
        return Some(None);
    }
    if !typed.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let count = js_number(typed)?;
    #[allow(clippy::cast_possible_truncation)]
    (count >= 1.0 && count <= f64::from(CAPACITY_MAX)).then_some(Some(count as i64))
}

/// Turns one row into a class to add, or says what is wrong with it.
///
/// # Errors
///
/// The row's line and the sentence that says what is wrong.
pub fn class_row(raw: &Value, index: usize) -> Result<ParsedClassRow, RowProblem> {
    let (cells, line) = domain_operations::bulk::read_source(raw, index);
    let fail = |message: String| RowProblem { line, message };

    let name = cells.field("name", 200);
    if name.is_empty() {
        return Err(fail("The {group} name is missing.".to_owned()));
    }
    if js::len(&name) > CLASS_NAME_MAX {
        return Err(fail(format!(
            "The {{group}} name is over {CLASS_NAME_MAX} characters."
        )));
    }
    let Some(stage) = read_stage(&cells.field("stage", 40)) else {
        return Err(fail(format!(
            "Stage \"{}\" is not one of {}.",
            cells.field("stage", 40),
            STAGES.join(", ")
        )));
    };
    let typed = cut_utf16(cells.string("sections"), 400);
    let parsed = parse_names(&split_names(&typed), SECTION_NAME_MAX);
    if !parsed.too_long.is_empty() {
        return Err(fail(format!(
            "{{A section}} name is over {SECTION_NAME_MAX} characters."
        )));
    }
    if parsed.names.len() > SECTIONS_PER_CLASS_MAX {
        return Err(fail(format!(
            "{{A group}} can have at most {SECTIONS_PER_CLASS_MAX} {{section.many}}."
        )));
    }
    let Some(capacity) = read_capacity(&cells.field("capacity", 10)) else {
        return Err(fail(format!(
            "Places \"{}\" must be a whole number from 1 to {CAPACITY_MAX}.",
            cells.field("capacity", 10)
        )));
    };
    if capacity.is_some() && parsed.names.is_empty() {
        return Err(fail(
            "Places are for {a section}; add the {section}'s name as well.".to_owned(),
        ));
    }
    Ok(ParsedClassRow {
        line,
        name,
        stage,
        sections: parsed
            .names
            .into_iter()
            .map(|name| SectionWish { name, capacity })
            .collect(),
    })
}

/// Joins the rows that name the same class. A file may give a class once with all its sections, or
/// once for each section; both come out as one class with its sections. A class that appears twice
/// with different stages keeps the first stage. A section named twice is kept once, with the places
/// the first mention gave unless only a later one did.
#[must_use]
pub fn merge_classes(rows: Vec<ParsedClassRow>) -> Vec<ParsedClassRow> {
    let mut merged: Vec<ParsedClassRow> = Vec::new();
    for row in rows {
        let key = row.name.to_lowercase();
        let Some(have) = merged.iter_mut().find(|m| m.name.to_lowercase() == key) else {
            merged.push(row);
            continue;
        };
        if have.stage.is_none() {
            have.stage = row.stage;
        }
        for section in row.sections {
            let lower = section.name.to_lowercase();
            match have
                .sections
                .iter_mut()
                .find(|s| s.name.to_lowercase() == lower)
            {
                None => have.sections.push(section),
                Some(same) if same.capacity.is_none() => same.capacity = section.capacity,
                Some(_) => {}
            }
        }
    }
    merged
}

/// A section to add to a class the institution already has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NewSection {
    /// The class.
    pub class_id: String,
    /// The line that asked for it.
    pub line: i64,
    /// The section's name.
    pub name: String,
    /// Places, or no limit.
    pub capacity: Option<i64>,
}

/// What the file asks for, set against what the institution already has.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassPlan {
    /// Classes the institution lacks.
    pub new_classes: Vec<ParsedClassRow>,
    /// Sections to add to classes it has.
    pub new_sections: Vec<NewSection>,
    /// Classes and sections in the file it already had.
    pub already_there: usize,
    /// Classes that would end up with more sections than one may have; left out whole.
    pub problems: Vec<RowProblem>,
}

/// A class the institution has, with its sections' names.
#[derive(Debug, Clone)]
pub struct StoredClass {
    /// The class.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Where it sits in the list.
    pub position: i32,
    /// The names of its sections.
    pub sections: Vec<String>,
}

/// Sets the file's classes against the institution's own. A class it lacks is added; one it has
/// gets only the sections it lacks; whatever is already there is left exactly as it is.
#[must_use]
pub fn plan_classes(wanted: &[ParsedClassRow], have: &[StoredClass]) -> ClassPlan {
    let mut plan = ClassPlan {
        new_classes: Vec::new(),
        new_sections: Vec::new(),
        already_there: 0,
        problems: Vec::new(),
    };
    for item in wanted {
        let key = item.name.to_lowercase();
        // The last of two classes with one name wins, as the legacy's map did.
        let Some(existing) = have.iter().rev().find(|c| c.name.to_lowercase() == key) else {
            plan.new_classes.push(item.clone());
            continue;
        };
        plan.already_there += 1;
        let names: Vec<String> = existing.sections.iter().map(|s| s.to_lowercase()).collect();
        let fresh: Vec<&SectionWish> = item
            .sections
            .iter()
            .filter(|s| !names.contains(&s.name.to_lowercase()))
            .collect();
        plan.already_there += item.sections.len() - fresh.len();
        let total = existing.sections.len() + fresh.len();
        if total > SECTIONS_PER_CLASS_MAX {
            plan.problems.push(RowProblem {
                line: item.line,
                message: format!(
                    "{} would have {total} {{section.many}}; {{a group}} can have at most {SECTIONS_PER_CLASS_MAX}.",
                    escape_braces(&existing.name)
                ),
            });
            continue;
        }
        for section in fresh {
            plan.new_sections.push(NewSection {
                class_id: existing.id.clone(),
                line: item.line,
                name: section.name.clone(),
                capacity: section.capacity,
            });
        }
    }
    plan
}
