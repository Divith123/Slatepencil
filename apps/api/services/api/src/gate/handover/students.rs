//! Finding the children the gate asks about.

use api_contract::ApiError;
use domain_core::names::full_name;
use sqlx::{FromRow, PgConnection};

use crate::{error::AppError, http::like_pattern};

/// A student on the register, as the gate finds them.
#[derive(Debug, Clone, FromRow)]
pub(in crate::gate) struct Found {
    pub(in crate::gate) id: String,
    first_name: String,
    last_name: String,
    pub(in crate::gate) admission_number: Option<String>,
    pub(in crate::gate) class_name: Option<String>,
}

impl Found {
    /// Their name as it is shown.
    pub(in crate::gate) fn name(&self) -> String {
        full_name(&self.first_name, Some(&self.last_name))
    }
}

/// Students on the register whose name or number matches, by name, with the class each is in.
/// Empty text matches everyone, so a caller that must not browse the register checks its own
/// minimum length first. `text` is already trimmed, cut and lower-cased.
pub(in crate::gate) async fn find_active(
    conn: &mut PgConnection,
    workspace: &str,
    text: &str,
    limit: i64,
) -> Result<Vec<Found>, sqlx::Error> {
    let pattern = (!text.is_empty()).then(|| like_pattern(text));
    sqlx::query_as(
        "select s.id, s.first_name, s.last_name, s.admission_number, c.name as class_name
           from student s left join school_class c on c.id = s.class_id
          where s.workspace_id = $1 and s.status = 'active'
            and ($2::text is null or lower(concat_ws(' ', s.first_name, s.last_name)) like $2
                 or lower(coalesce(s.admission_number, '')) like $2)
          order by s.first_name, s.last_name, s.id
          limit $3",
    )
    .bind(workspace)
    .bind(pattern)
    .bind(limit)
    .fetch_all(conn)
    .await
}

/// The name of a student by their id, or `"them"`/`"They"` words the caller chooses when there is
/// no such student.
pub(in crate::gate) async fn name_of(
    conn: &mut PgConnection,
    id: &str,
) -> Result<Option<String>, sqlx::Error> {
    let row: Option<(String, String)> =
        sqlx::query_as("select first_name, last_name from student where id = $1")
            .bind(id)
            .fetch_optional(conn)
            .await?;
    Ok(row.map(|(first, last)| full_name(&first, Some(&last))))
}

/// A student of this institution, by their id: their status, or a 404.
pub(in crate::gate) async fn on_register(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<String, AppError> {
    let status: Option<String> =
        sqlx::query_scalar("select status from student where workspace_id = $1 and id = $2")
            .bind(workspace)
            .bind(id)
            .fetch_optional(conn)
            .await?;
    status.ok_or_else(|| ApiError::not_found("That person is not on the register.").into())
}
