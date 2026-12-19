//! The words of the institution a request belongs to.

use domain_institution::vocabulary::{Terms, terms_of_workspace};
use sqlx::PgConnection;

/// The words of an institution; a school's when it is not found.
///
/// # Errors
///
/// The database error.
pub async fn terms_of(conn: &mut PgConnection, workspace_id: &str) -> Result<Terms, sqlx::Error> {
    let row: Option<(String, String, String, serde_json::Value)> = sqlx::query_as(
        "select type, institution_kind, country_code, registration from workspace where id = $1",
    )
    .bind(workspace_id)
    .fetch_optional(conn)
    .await?;
    Ok(row.map_or_else(
        Terms::default,
        |(kind, institution_kind, country, registration)| {
            terms_of_workspace(&kind, &institution_kind, &country, &registration)
        },
    ))
}
