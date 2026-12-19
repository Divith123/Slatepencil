//! What several imports look up: the institution's classes and its students by admission number.

use std::collections::HashMap;

use domain_academic::classes::{MatchableClass, Matched, match_class};
use domain_operations::bulk::ClassFind;
use sqlx::PgConnection;

/// A class, as a spreadsheet names it.
#[derive(Debug, Clone)]
pub struct NamedClass {
    /// The class.
    pub id: String,
    /// Its name.
    pub name: String,
}

impl MatchableClass for NamedClass {
    fn name(&self) -> &str {
        &self.name
    }
}

/// The institution's classes.
///
/// # Errors
///
/// The database error.
pub(in crate::bulk) async fn classes_of(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<Vec<NamedClass>, sqlx::Error> {
    let rows: Vec<(String, String)> =
        sqlx::query_as("select id, name from school_class where workspace_id = $1")
            .bind(workspace)
            .fetch_all(conn)
            .await?;
    Ok(rows
        .into_iter()
        .map(|(id, name)| NamedClass { id, name })
        .collect())
}

/// The class a cell names, among `classes`.
pub(in crate::bulk) fn class_finder(classes: &[NamedClass]) -> impl Fn(&str) -> ClassFind + '_ {
    move |name| match match_class(name, classes) {
        Matched::One(found) => ClassFind::One(found.id.clone()),
        Matched::None { ambiguous: true } => ClassFind::Ambiguous,
        Matched::None { ambiguous: false } => ClassFind::Missing,
    }
}

/// The institution's students by admission number in lower case.
///
/// # Errors
///
/// The database error.
pub(in crate::bulk) async fn students_by_number(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<HashMap<String, String>, sqlx::Error> {
    let rows: Vec<(String, String)> = sqlx::query_as(
        "select lower(admission_number), id from student
          where workspace_id = $1 and admission_number is not null",
    )
    .bind(workspace)
    .fetch_all(conn)
    .await?;
    Ok(rows.into_iter().collect())
}
