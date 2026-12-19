//! Who teaches what to whom, from the timetable: the question homework and the curriculum ask
//! before they let a teacher write.

use std::collections::HashSet;

use sqlx::PgConnection;

use crate::error::AppError;

/// One section of a class (or the class itself, when it has none) and who teaches it a subject.
#[derive(Debug, Clone)]
pub(crate) struct SectionTeaching {
    /// The section, or none for a class taught without sections.
    pub(crate) section_id: Option<String>,
    /// Its name (empty for the class itself).
    pub(crate) name: String,
    /// `(membership, name)` of each teacher.
    pub(crate) teachers: Vec<(String, String)>,
}

/// The sections a syllabus is taught to and, from the timetable, who teaches each of them the
/// subject. A class with no sections is taught as one, under no section. A lesson kept with no
/// section is the whole class's, so it counts for every section.
pub(crate) async fn teaching_of(
    conn: &mut PgConnection,
    workspace: &str,
    class_id: &str,
    subject_id: &str,
) -> Result<Vec<SectionTeaching>, AppError> {
    let mut sections: Vec<(Option<String>, String)> = sqlx::query_as::<_, (String, String)>(
        "select id, name from class_section where class_id = $1 order by name, id",
    )
    .bind(class_id)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .map(|(id, name)| (Some(id), name))
    .collect();
    if sections.is_empty() {
        sections.push((None, String::new()));
    }
    let lessons: Vec<(Option<String>, String, String)> = sqlx::query_as(
        "select distinct e.section_id, m.id, u.name
           from timetable_entry e
           join workspace_member m on m.id = e.teacher_id
           join \"user\" u on u.id = m.user_id
          where e.workspace_id = $1 and e.class_id = $2 and e.subject_id = $3 and e.teacher_id is not null
          order by u.name, m.id",
    )
    .bind(workspace)
    .bind(class_id)
    .bind(subject_id)
    .fetch_all(conn)
    .await?;
    Ok(sections
        .into_iter()
        .map(|(section_id, name)| {
            let mut teachers: Vec<(String, String)> = Vec::new();
            for (lesson_section, id, teacher) in &lessons {
                let counts = lesson_section.is_none() || *lesson_section == section_id;
                if counts && !teachers.iter().any(|(seen, _)| seen == id) {
                    teachers.push((id.clone(), teacher.clone()));
                }
            }
            SectionTeaching {
                section_id,
                name,
                teachers,
            }
        })
        .collect())
}

/// The `(class, subject)` pairs a member teaches, from the timetable, as `class:subject` keys.
pub(crate) async fn taught_by(
    conn: &mut PgConnection,
    workspace: &str,
    member: &str,
    class_ids: &[String],
) -> Result<HashSet<String>, AppError> {
    if class_ids.is_empty() {
        return Ok(HashSet::new());
    }
    let rows: Vec<(String, String)> = sqlx::query_as(
        "select distinct class_id, subject_id from timetable_entry
          where workspace_id = $1 and teacher_id = $2 and class_id = any($3)",
    )
    .bind(workspace)
    .bind(member)
    .bind(class_ids)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(class, subject)| format!("{class}:{subject}"))
        .collect())
}

/// Whether a member teaches the subject to this class. A lesson kept with no section is the whole
/// class's, so it counts for every section; work set for the whole class may be set by anyone who
/// teaches the subject to any part of it.
pub(crate) async fn teaches_subject_to(
    conn: &mut PgConnection,
    workspace: &str,
    member: &str,
    class_id: &str,
    subject_id: &str,
    section_id: Option<&str>,
) -> Result<bool, AppError> {
    Ok(sqlx::query_scalar(
        "select exists (
            select 1 from timetable_entry e
             where e.workspace_id = $1 and e.class_id = $2 and e.subject_id = $3 and e.teacher_id = $4
               and ($5::text is null or e.section_id = $5 or e.section_id is null))",
    )
    .bind(workspace)
    .bind(class_id)
    .bind(subject_id)
    .bind(member)
    .bind(section_id)
    .fetch_one(conn)
    .await?)
}
