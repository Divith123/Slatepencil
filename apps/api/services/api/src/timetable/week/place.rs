//! The group of students that keeps its own register and timetable: a section, or a class that
//! has none.

use api_contract::ApiError;
use domain_core::names::compare_names;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::error::AppError;

/// One group of students that keeps its own register and timetable.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ClassPlace {
    /// The class.
    pub class_id: String,
    /// Its name.
    pub class_name: String,
    /// The section, or none for a class without sections.
    pub section_id: Option<String>,
    /// Its name.
    pub section_name: Option<String>,
}

impl ClassPlace {
    /// `Class 5 · A`, or just `Class 5` for a class with no sections.
    #[must_use]
    pub fn name(&self) -> String {
        place_name(&self.class_name, self.section_name.as_deref())
    }
}

/// `Class 5 · A`, or just `Class 5` when there is no section.
#[must_use]
pub fn place_name(class_name: &str, section_name: Option<&str>) -> String {
    match section_name.filter(|s| !s.is_empty()) {
        Some(section) => format!("{class_name} · {section}"),
        None => class_name.to_owned(),
    }
}

/// The class and section a request names, or a 400/404 when it names none or one that is not ours.
/// An empty id counts as none.
///
/// # Errors
///
/// 400 "Choose {a group}." without a class; 404 for a class or section that is not this
/// institution's.
pub async fn find_place(
    conn: &mut PgConnection,
    workspace: &str,
    class_id: Option<&str>,
    section_id: Option<&str>,
) -> Result<ClassPlace, AppError> {
    let class_id = class_id
        .filter(|id| !id.is_empty())
        .ok_or_else(|| ApiError::invalid("Choose {a group}."))?;
    let class: Option<(String, String)> =
        sqlx::query_as("select id, name from school_class where id = $1 and workspace_id = $2")
            .bind(class_id)
            .bind(workspace)
            .fetch_optional(&mut *conn)
            .await?;
    let (class_id, class_name) =
        class.ok_or_else(|| ApiError::not_found("That {group} was not found."))?;
    let Some(section_id) = section_id.filter(|id| !id.is_empty()) else {
        return Ok(ClassPlace {
            class_id,
            class_name,
            section_id: None,
            section_name: None,
        });
    };
    let section: Option<(String, String)> =
        sqlx::query_as("select id, name from class_section where id = $1 and class_id = $2")
            .bind(section_id)
            .bind(&class_id)
            .fetch_optional(conn)
            .await?;
    let (section_id, section_name) =
        section.ok_or_else(|| ApiError::not_found("That {section} was not found."))?;
    Ok(ClassPlace {
        class_id,
        class_name,
        section_id: Some(section_id),
        section_name: Some(section_name),
    })
}

/// The first place in the order the class list is kept in: the first class (position, then name),
/// its first section in name order, or the class itself when it has none.
///
/// # Errors
///
/// 404 "There are no {group.many} yet." without a class.
pub async fn first_place(conn: &mut PgConnection, workspace: &str) -> Result<ClassPlace, AppError> {
    let class: Option<(String, String)> = sqlx::query_as(
        "select id, name from school_class where workspace_id = $1 order by position, name limit 1",
    )
    .bind(workspace)
    .fetch_optional(&mut *conn)
    .await?;
    let (class_id, class_name) =
        class.ok_or_else(|| ApiError::not_found("There are no {group.many} yet."))?;
    let mut sections: Vec<(String, String)> =
        sqlx::query_as("select id, name from class_section where class_id = $1")
            .bind(&class_id)
            .fetch_all(conn)
            .await?;
    sections.sort_by(|a, b| compare_names(&a.1, &b.1));
    let first = sections.into_iter().next();
    Ok(ClassPlace {
        class_id,
        class_name,
        section_id: first.as_ref().map(|s| s.0.clone()),
        section_name: first.map(|s| s.1),
    })
}

/// The place a request names, or, with `first=1` and no class named, the first place.
///
/// # Errors
///
/// As [`find_place`] and [`first_place`].
pub async fn place_of(
    conn: &mut PgConnection,
    workspace: &str,
    class_id: Option<&str>,
    section_id: Option<&str>,
    first: Option<&str>,
) -> Result<ClassPlace, AppError> {
    if first == Some("1") && class_id.is_none_or(str::is_empty) {
        first_place(conn, workspace).await
    } else {
        find_place(conn, workspace, class_id, section_id).await
    }
}

#[cfg(test)]
mod tests {
    use super::place_name;

    #[test]
    fn a_group_is_named_by_its_class_and_section() {
        assert_eq!(place_name("Class 5", Some("A")), "Class 5 · A");
        assert_eq!(place_name("Class 5", None), "Class 5");
        assert_eq!(place_name("Class 5", Some("")), "Class 5");
    }
}
