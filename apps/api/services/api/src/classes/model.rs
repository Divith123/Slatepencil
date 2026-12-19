//! A class with its sections, class teachers and the counts the screens show.

use api_contract::ApiError;
use domain_core::names::compare_names;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

/// The class teacher of a section.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ClassTeacher {
    /// The member (`workspace_member.id`).
    pub id: String,
    /// Their name.
    pub name: String,
    /// Their picture, or `null`.
    pub image: Option<String>,
}

/// A division of a class.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Section {
    /// The section.
    pub id: String,
    /// `A`, `B`, …
    pub name: String,
    /// Students in it.
    pub student_count: i64,
    /// How many students it can hold, or `null` for no limit. Admissions will not offer past it.
    pub capacity: Option<i32>,
    /// The class teacher, or `null`.
    pub class_teacher: Option<ClassTeacher>,
}

/// A class (grade) of the institution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Class {
    /// The class.
    pub id: String,
    /// `Class 5`.
    pub name: String,
    /// One of the stages, or `null`.
    pub stage: Option<String>,
    /// Display order.
    pub position: i32,
    /// Students in it.
    pub student_count: i64,
    /// Lines of the fee structure that apply to this class; they go when it does.
    pub fee_count: i64,
    /// Its sections, in name order.
    pub sections: Vec<Section>,
}

/// A class row before its sections are attached.
#[derive(FromRow)]
pub(super) struct Row {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) stage: Option<String>,
    pub(super) position: i32,
}

#[derive(FromRow)]
struct SectionRow {
    id: String,
    class_id: String,
    name: String,
    capacity: Option<i32>,
    teacher_id: Option<String>,
    teacher_name: Option<String>,
    teacher_image: Option<String>,
}

#[derive(FromRow)]
struct Count {
    key: Option<String>,
    n: i64,
}

fn counts(rows: Vec<Count>) -> std::collections::HashMap<String, i64> {
    rows.into_iter()
        .filter_map(|c| c.key.map(|k| (k, c.n)))
        .collect()
}

/// Attaches sections, class teachers and counts to `rows`, keeping their order.
pub(super) async fn with_sections(
    conn: &mut PgConnection,
    rows: Vec<Row>,
) -> Result<Vec<Class>, sqlx::Error> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
    let sections: Vec<SectionRow> = sqlx::query_as(
        "select s.id, s.class_id, s.name, s.capacity, m.id as teacher_id, u.name as teacher_name, u.image as teacher_image
           from class_section s
           left join workspace_member m on m.id = s.class_teacher_id
           left join \"user\" u on u.id = m.user_id
          where s.class_id = any($1)",
    )
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?;
    let per_class = counts(
        sqlx::query_as("select class_id as key, count(*)::bigint as n from student where class_id = any($1) group by class_id")
            .bind(&ids)
            .fetch_all(&mut *conn)
            .await?,
    );
    let per_section = counts(
        sqlx::query_as("select section_id as key, count(*)::bigint as n from student where class_id = any($1) group by section_id")
            .bind(&ids)
            .fetch_all(&mut *conn)
            .await?,
    );
    let fees = counts(
        sqlx::query_as("select class_id as key, count(*)::bigint as n from fee_item where class_id = any($1) group by class_id")
            .bind(&ids)
            .fetch_all(&mut *conn)
            .await?,
    );

    Ok(rows
        .into_iter()
        .map(|row| {
            let mut mine: Vec<Section> = sections
                .iter()
                .filter(|s| s.class_id == row.id)
                .map(|s| Section {
                    id: s.id.clone(),
                    name: s.name.clone(),
                    student_count: per_section.get(&s.id).copied().unwrap_or(0),
                    capacity: s.capacity,
                    class_teacher: match (&s.teacher_id, &s.teacher_name) {
                        (Some(id), Some(name)) => Some(ClassTeacher {
                            id: id.clone(),
                            name: name.clone(),
                            image: s.teacher_image.clone(),
                        }),
                        _ => None,
                    },
                })
                .collect();
            mine.sort_by(|a, b| compare_names(&a.name, &b.name));
            Class {
                student_count: per_class.get(&row.id).copied().unwrap_or(0),
                fee_count: fees.get(&row.id).copied().unwrap_or(0),
                id: row.id,
                name: row.name,
                stage: row.stage,
                position: row.position,
                sections: mine,
            }
        })
        .collect())
}

/// Every class of the institution, in display order.
pub(super) async fn list(
    conn: &mut PgConnection,
    workspace_id: &str,
) -> Result<Vec<Class>, sqlx::Error> {
    let rows = sqlx::query_as("select id, name, stage, position from school_class where workspace_id = $1 order by position, name")
        .bind(workspace_id)
        .fetch_all(&mut *conn)
        .await?;
    with_sections(conn, rows).await
}

/// One class of the institution.
///
/// # Errors
///
/// 404 when there is no such class here.
pub(super) async fn get(
    conn: &mut PgConnection,
    workspace_id: &str,
    id: &str,
) -> Result<Class, crate::error::AppError> {
    let row = find(conn, workspace_id, id).await?;
    with_sections(conn, vec![row])
        .await?
        .pop()
        .ok_or_else(|| ApiError::not_found("That {group} was not found.").into())
}

/// The class row, or a 404 in the institution's own words.
pub(super) async fn find(
    conn: &mut PgConnection,
    workspace_id: &str,
    id: &str,
) -> Result<Row, crate::error::AppError> {
    let row = sqlx::query_as(
        "select id, name, stage, position from school_class where id = $1 and workspace_id = $2",
    )
    .bind(id)
    .bind(workspace_id)
    .fetch_optional(conn)
    .await?;
    row.ok_or_else(|| ApiError::not_found("That {group} was not found.").into())
}
