//! Moving students up at the end of a year, as a plan. A plan says where each group of students (a
//! class and section) goes, and may set aside single students who stay or leave. Everything here is
//! plain data in and out so the rules can be checked without a database.

use std::{cmp::Ordering, collections::HashMap};

use domain_core::names::compare_names;
use serde_json::{Map, Value};

use super::types::{ClassInfo, Destination, Exception, Outcome, Unit, unit_key};

/// `a` before `b` the way `localeCompare("en", { numeric: true })` orders them: ignoring case and
/// accents first, and for names that differ only there, the lower-case spelling first.
pub(super) fn locale_order(a: &str, b: &str) -> Ordering {
    compare_names(a, b).then_with(|| {
        a.chars()
            .zip(b.chars())
            .find(|(x, y)| x != y)
            .map_or(Ordering::Equal, |(x, y)| {
                y.is_lowercase().cmp(&x.is_lowercase())
            })
    })
}

/// Classes in the order they are shown, which is the order students climb them.
///
/// ```
/// use domain_academic::rollover::{in_order, ClassInfo};
///
/// let class = |id: &str, name: &str, position| ClassInfo { id: id.into(), name: name.into(), position, sections: vec![] };
/// let ordered = in_order(&[class("a", "Class 10", 0), class("b", "Class 2", 0), class("c", "Z", -1)]);
/// assert_eq!(ordered.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["c", "b", "a"]);
/// ```
#[must_use]
pub fn in_order(classes: &[ClassInfo]) -> Vec<ClassInfo> {
    let mut ordered = classes.to_vec();
    ordered.sort_by(|a, b| {
        a.position
            .cmp(&b.position)
            .then_with(|| compare_names(&a.name, &b.name))
    });
    ordered
}

/// Where each group goes unless told otherwise, in the order of `units`.
///
/// - A school climbs its classes: Class 5 A goes to Class 6 A, and the last class graduates.
/// - A college or university climbs the years of a programme, which it keeps as sections: Year 1
///   goes to Year 2 of the same programme, and the last year graduates.
/// - Anywhere else (courses, centres) nobody is moved on without being asked, so everyone stays.
#[must_use]
pub fn default_destinations(
    institution: &str,
    classes: &[ClassInfo],
    units: &[Unit],
) -> Vec<(String, Destination)> {
    let ordered = in_order(classes);
    units
        .iter()
        .map(|unit| {
            let key = unit_key(&unit.class_id, unit.section_id.as_deref());
            let here = ordered.iter().position(|c| c.id == unit.class_id);
            let current = here.and_then(|at| ordered.get(at));
            let destination = match (institution, here, current) {
                ("school", Some(at), Some(_)) => school_step(&ordered, at, unit),
                ("college" | "university", _, Some(current)) if unit.section_id.is_some() => {
                    programme_step(current, unit)
                }
                _ => Destination::Repeat,
            };
            (key, destination)
        })
        .collect()
}

fn school_step(ordered: &[ClassInfo], at: usize, unit: &Unit) -> Destination {
    let Some(next) = ordered.get(at + 1) else {
        return Destination::Graduate;
    };
    let wanted = unit.section_name.to_lowercase();
    let same = next
        .sections
        .iter()
        .find(|section| section.name.to_lowercase() == wanted);
    Destination::Move {
        class_id: next.id.clone(),
        section_id: same.map(|s| s.id.clone()),
    }
}

fn programme_step(current: &ClassInfo, unit: &Unit) -> Destination {
    let mut years = current.sections.clone();
    years.sort_by(|a, b| compare_names(&a.name, &b.name));
    let at = years
        .iter()
        .position(|s| Some(&s.id) == unit.section_id.as_ref());
    // A section that is not one of the class's reads as position -1 in the legacy, so the "next" is
    // the first one.
    let next = years.get(at.map_or(0, |i| i + 1));
    next.map_or(Destination::Graduate, |next| Destination::Move {
        class_id: current.id.clone(),
        section_id: Some(next.id.clone()),
    })
}

/// What happens to a student given where their group goes and whether they were set aside. A move
/// to the very place they already are is staying put, and is reported as such.
///
/// ```
/// use domain_academic::rollover::{result_of, Destination, Exception, Outcome};
///
/// let stay = result_of("c1", None, &Destination::Move { class_id: "c1".into(), section_id: None }, None);
/// assert_eq!(stay, Outcome::Repeated);
/// assert_eq!(result_of("c1", None, &Destination::Graduate, Some(Exception::Leave)), Outcome::Left);
/// ```
#[must_use]
pub fn result_of(
    class_id: &str,
    section_id: Option<&str>,
    destination: &Destination,
    exception: Option<Exception>,
) -> Outcome {
    match (exception, destination) {
        (Some(Exception::Leave), _) => Outcome::Left,
        (Some(Exception::Repeat), _) | (None, Destination::Repeat) => Outcome::Repeated,
        (None, Destination::Graduate) => Outcome::Graduated,
        (
            None,
            Destination::Move {
                class_id: to_class,
                section_id: to_section,
            },
        ) => {
            if to_class == class_id && to_section.as_deref() == section_id {
                Outcome::Repeated
            } else {
                Outcome::Promoted {
                    class_id: to_class.clone(),
                    section_id: to_section.clone(),
                }
            }
        }
    }
}

/// A plan as the request wrote it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RawPlan {
    /// Where each group goes, by [`unit_key`]. A group named twice keeps its last move.
    pub moves: HashMap<String, Destination>,
    /// Students set aside, by id.
    pub exceptions: HashMap<String, Exception>,
}

fn record(value: &Value) -> Option<&Map<String, Value>> {
    value.as_object()
}

fn id_or_none(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn read_move(item: &Value) -> Result<(String, Destination), &'static str> {
    const MISSING: &str = "A move is missing the group it is for, or where it goes.";
    let item = record(item).ok_or(MISSING)?;
    let class_id = item.get("classId").and_then(Value::as_str).ok_or(MISSING)?;
    let to = item.get("to").and_then(record).ok_or(MISSING)?;
    let destination = match to.get("kind").and_then(Value::as_str) {
        Some("graduate") => Destination::Graduate,
        Some("repeat") => Destination::Repeat,
        Some("move") if to.get("classId").is_some_and(Value::is_string) => Destination::Move {
            class_id: to
                .get("classId")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            section_id: id_or_none(to.get("sectionId")),
        },
        _ => {
            return Err("A group is sent somewhere that is not a place, staying put or leaving.");
        }
    };
    Ok((
        unit_key(class_id, id_or_none(item.get("sectionId")).as_deref()),
        destination,
    ))
}

/// Reads the plan out of a request body, or says what is wrong with it.
///
/// # Errors
///
/// The sentence for a plan that names no moves, a move without its group or place, or a student set
/// aside without an action.
///
/// ```
/// use domain_academic::rollover::read_plan;
/// use serde_json::json;
///
/// let plan = read_plan(&json!({"moves": [{"classId": "c1", "to": {"kind": "graduate"}}]})).unwrap();
/// assert_eq!(plan.moves.len(), 1);
/// assert_eq!(read_plan(&json!({})).unwrap_err(), "Say where each group goes.");
/// ```
pub fn read_plan(body: &Value) -> Result<RawPlan, String> {
    let empty = Map::new();
    let root = record(body).unwrap_or(&empty);
    let Some(items) = root.get("moves").and_then(Value::as_array) else {
        return Err("Say where each group goes.".to_owned());
    };
    let mut plan = RawPlan::default();
    for item in items {
        let (key, destination) = read_move(item).map_err(str::to_owned)?;
        plan.moves.insert(key, destination);
    }
    let listed = match root.get("exceptions") {
        None | Some(Value::Null) => &[][..],
        Some(Value::Array(items)) => items.as_slice(),
        Some(_) => return Err("The {person.many} set aside must be a list.".to_owned()),
    };
    for item in listed {
        let aside = record(item).and_then(|item| {
            let id = item.get("studentId").and_then(Value::as_str)?;
            let action = match item.get("action").and_then(Value::as_str)? {
                "repeat" => Exception::Repeat,
                "leave" => Exception::Leave,
                _ => return None,
            };
            Some((id.to_owned(), action))
        });
        let (id, action) =
            aside.ok_or_else(|| "{A person} set aside needs to stay or to leave.".to_owned())?;
        plan.exceptions.insert(id, action);
    }
    Ok(plan)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rollover::SectionInfo;
    use serde_json::json;

    fn class(id: &str, name: &str, position: i64, sections: &[(&str, &str)]) -> ClassInfo {
        ClassInfo {
            id: id.into(),
            name: name.into(),
            position,
            sections: sections
                .iter()
                .map(|(id, name)| SectionInfo {
                    id: (*id).into(),
                    name: (*name).into(),
                })
                .collect(),
        }
    }

    fn unit(class_id: &str, section: Option<(&str, &str)>) -> Unit {
        Unit {
            class_id: class_id.into(),
            class_name: String::new(),
            section_id: section.map(|s| s.0.into()),
            section_name: section.map_or_default(|s| s.1.into()),
            students: 1,
        }
    }

    #[test]
    fn a_school_climbs_by_section_name_and_graduates_the_last_class() {
        let classes = [
            class("c5", "Class 5", 5, &[("5a", "A"), ("5b", "B")]),
            class("c6", "Class 6", 6, &[("6a", "a")]),
        ];
        let units = [
            unit("c5", Some(("5a", "A"))),
            unit("c5", Some(("5b", "B"))),
            unit("c6", Some(("6a", "a"))),
        ];
        let got = default_destinations("school", &classes, &units);
        assert_eq!(
            got[0].1,
            Destination::Move {
                class_id: "c6".into(),
                section_id: Some("6a".into())
            }
        );
        assert_eq!(
            got[1].1,
            Destination::Move {
                class_id: "c6".into(),
                section_id: None
            }
        );
        assert_eq!(got[2].1, Destination::Graduate);
    }

    #[test]
    fn a_college_climbs_the_years_of_a_programme_and_other_kinds_stay() {
        let classes = [class("p", "BSc", 0, &[("y1", "Year 1"), ("y2", "Year 2")])];
        let units = [
            unit("p", Some(("y1", "Year 1"))),
            unit("p", Some(("y2", "Year 2"))),
        ];
        let got = default_destinations("college", &classes, &units);
        assert_eq!(
            got[0].1,
            Destination::Move {
                class_id: "p".into(),
                section_id: Some("y2".into())
            }
        );
        assert_eq!(got[1].1, Destination::Graduate);
        assert_eq!(
            default_destinations("coaching", &classes, &units)[0].1,
            Destination::Repeat
        );
    }

    #[test]
    fn a_plan_is_read_or_refused_in_the_legacy_words() {
        for (body, said) in [
            (json!({}), "Say where each group goes."),
            (
                json!({"moves": [5]}),
                "A move is missing the group it is for, or where it goes.",
            ),
            (
                json!({"moves": [{"classId": "c", "to": {"kind": "move"}}]}),
                "A group is sent somewhere that is not a place, staying put or leaving.",
            ),
            (
                json!({"moves": [], "exceptions": {}}),
                "The {person.many} set aside must be a list.",
            ),
            (
                json!({"moves": [], "exceptions": [{"studentId": "s", "action": "x"}]}),
                "{A person} set aside needs to stay or to leave.",
            ),
        ] {
            assert_eq!(read_plan(&body).unwrap_err(), said, "{body}");
        }
        let plan = read_plan(&json!({
            "moves": [{"classId": "c", "sectionId": "", "to": {"kind": "move", "classId": "d", "sectionId": "s"}}],
            "exceptions": [{"studentId": "x", "action": "leave"}]
        }))
        .unwrap();
        assert_eq!(
            plan.moves.get("c:").cloned(),
            Some(Destination::Move {
                class_id: "d".into(),
                section_id: Some("s".into())
            })
        );
        assert_eq!(plan.exceptions.get("x"), Some(&Exception::Leave));
    }

    #[test]
    fn who_is_set_aside_beats_where_the_group_goes() {
        let go = Destination::Move {
            class_id: "d".into(),
            section_id: None,
        };
        assert_eq!(
            result_of("c", None, &go, Some(Exception::Repeat)),
            Outcome::Repeated
        );
        assert_eq!(
            result_of("c", None, &Destination::Graduate, Some(Exception::Leave)),
            Outcome::Left
        );
        assert_eq!(
            result_of("c", None, &go, None),
            Outcome::Promoted {
                class_id: "d".into(),
                section_id: None
            }
        );
    }
}
