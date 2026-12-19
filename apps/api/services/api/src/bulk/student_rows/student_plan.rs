//! Setting the rows of a student file, one after another, against the institution's classes and
//! students: where each student sits, which classes and sections the file has to make, and which
//! rows cannot be added.

use std::collections::{HashMap, HashSet};

use domain_academic::classes::name_for_new_class;
use domain_core::{
    names::{full_name, person_key},
    text::escape_braces,
};
use domain_operations::bulk::{ClassFind, ParsedStudentRow};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::bulk::engine::lookups::{NamedClass, class_finder, classes_of};

/// A section the file mentions that the institution lacks.
pub(in crate::bulk) struct NewSection {
    pub(in crate::bulk) id: String,
    pub(in crate::bulk) class_id: String,
    pub(in crate::bulk) name: String,
}

/// A student to add and where they sit.
pub(in crate::bulk) struct Placed {
    pub(in crate::bulk) row: ParsedStudentRow,
    pub(in crate::bulk) id: String,
    pub(in crate::bulk) class_id: Option<String>,
    pub(in crate::bulk) section_id: Option<String>,
}

/// What the write needs.
pub(in crate::bulk) struct StudentPlan {
    pub(in crate::bulk) placed: Vec<Placed>,
    pub(in crate::bulk) new_classes: Vec<NamedClass>,
    pub(in crate::bulk) new_sections: Vec<NewSection>,
    pub(in crate::bulk) next_position: i32,
    /// The names of the classes the file would create.
    pub(in crate::bulk) classes_to_create: Vec<String>,
}

/// What became of one row.
pub(in crate::bulk) enum Placing {
    Placed(Box<Placed>),
    /// The same student is there already.
    Already,
    Refused(String),
}

/// Sets the rows, one after another, against the institution's classes and students.
pub(in crate::bulk) struct Planner {
    create_missing: bool,
    known: Vec<NamedClass>,
    section_ids: HashMap<(String, String), String>,
    /// Each admission number in use, with the student who has it: how they are told apart, and how
    /// they are shown.
    taken: HashMap<String, (String, String)>,
    seen: HashSet<String>,
    pub(in crate::bulk) plan: StudentPlan,
}

impl Planner {
    pub(in crate::bulk) async fn load(
        conn: &mut PgConnection,
        ws: &str,
        create_missing: bool,
    ) -> Result<Self, sqlx::Error> {
        let known = classes_of(conn, ws).await?;
        let sections: Vec<(String, String, String)> = sqlx::query_as(
            "select s.id, s.class_id, s.name from class_section s
               join school_class c on c.id = s.class_id where c.workspace_id = $1 order by s.created_at, s.id",
        )
        .bind(ws)
        .fetch_all(&mut *conn)
        .await?;
        let people: Vec<(String, String, String)> = sqlx::query_as(
            "select lower(admission_number), first_name, last_name from student
              where workspace_id = $1 and admission_number is not null",
        )
        .bind(ws)
        .fetch_all(&mut *conn)
        .await?;
        let highest: Option<i32> =
            sqlx::query_scalar("select max(position) from school_class where workspace_id = $1")
                .bind(ws)
                .fetch_one(&mut *conn)
                .await?;
        let mut section_ids = HashMap::new();
        for (id, class_id, name) in sections {
            section_ids
                .entry((class_id, name.to_lowercase()))
                .or_insert(id);
        }
        Ok(Self {
            create_missing,
            known,
            section_ids,
            taken: people
                .into_iter()
                .map(|(number, first, last)| {
                    (
                        number,
                        (person_key(&first, &last), full_name(&first, Some(&last))),
                    )
                })
                .collect(),
            seen: HashSet::new(),
            plan: StudentPlan {
                placed: Vec::new(),
                new_classes: Vec::new(),
                new_sections: Vec::new(),
                next_position: highest.map_or(0, |p| p + 1),
                classes_to_create: Vec::new(),
            },
        })
    }

    /// The class a row names, made when the file may make it.
    fn class_for(&mut self, name: &str) -> Result<NamedClass, String> {
        let found = class_finder(&self.known)(name);
        if let ClassFind::One(id) = &found
            && let Some(class) = self.known.iter().find(|c| &c.id == id)
        {
            return Ok(class.clone());
        }
        if !self.create_missing {
            let shown = escape_braces(name);
            return Err(if found == ClassFind::Ambiguous {
                format!("More than one {{group}} fits \"{shown}\"; use its full name.")
            } else {
                format!("{{Group}} \"{shown}\" does not exist.")
            });
        }
        let made = NamedClass {
            id: Uuid::new_v4().to_string(),
            name: name_for_new_class(name, &self.known),
        };
        self.plan.classes_to_create.push(made.name.clone());
        self.plan.new_classes.push(made.clone());
        self.known.push(made.clone());
        Ok(made)
    }

    /// The section a row names in `class`, made when the file may make it.
    fn section_for(&mut self, class: &NamedClass, name: &str) -> Result<String, String> {
        let key = (class.id.clone(), name.to_lowercase());
        if let Some(existing) = self.section_ids.get(&key) {
            return Ok(existing.clone());
        }
        if !self.create_missing {
            return Err(format!(
                "{{Section}} \"{}\" does not exist in {}.",
                escape_braces(name),
                escape_braces(&class.name)
            ));
        }
        let id = Uuid::new_v4().to_string();
        self.plan.new_sections.push(NewSection {
            id: id.clone(),
            class_id: class.id.clone(),
            name: name.to_owned(),
        });
        self.section_ids.insert(key, id.clone());
        Ok(id)
    }

    pub(in crate::bulk) fn place(&mut self, row: ParsedStudentRow) -> Placing {
        if let Some(number) = &row.admission_number {
            let key = number.to_lowercase();
            if let Some((who, shown)) = self.taken.get(&key) {
                // The same student, loaded again, is no problem: they are there already.
                return if *who == person_key(&row.first_name, &row.last_name) {
                    Placing::Already
                } else {
                    Placing::Refused(format!(
                        "{{IdNumber}} {} is already used by {}.",
                        escape_braces(number),
                        escape_braces(shown)
                    ))
                };
            }
            if self.seen.contains(&key) {
                return Placing::Refused(format!(
                    "{{IdNumber}} {} appears twice in the file.",
                    escape_braces(number)
                ));
            }
        }
        let (mut class_id, mut section_id) = (None, None);
        if row.class_name.is_empty() {
            if !row.section_name.is_empty() {
                return Placing::Refused("{A section} needs {a group}.".to_owned());
            }
        } else {
            let class = match self.class_for(&row.class_name) {
                Ok(class) => class,
                Err(message) => return Placing::Refused(message),
            };
            class_id = Some(class.id.clone());
            if !row.section_name.is_empty() {
                match self.section_for(&class, &row.section_name) {
                    Ok(id) => section_id = Some(id),
                    Err(message) => return Placing::Refused(message),
                }
            }
        }
        if let Some(number) = &row.admission_number {
            self.seen.insert(number.to_lowercase());
        }
        Placing::Placed(Box::new(Placed {
            id: Uuid::new_v4().to_string(),
            row,
            class_id,
            section_id,
        }))
    }
}
