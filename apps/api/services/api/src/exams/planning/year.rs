//! The year an exam is filed under.

use api_contract::ApiError;
use domain_academic::years::year_containing;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{error::AppError, shared::workspace_now};

/// The year that is running, started on the spot if there is none: the one the institution's
/// country holds today. Work that belongs to a year (an exam) needs one, and nobody should have to
/// set years up before they can begin. Two requests that ask at once end up with the same year.
///
/// # Errors
///
/// A 404 when the institution has not been set up, else the database error.
pub(in crate::exams) async fn ensure_current(
    conn: &mut PgConnection,
    workspace_id: &str,
) -> Result<String, AppError> {
    let find =
        "select id from academic_year where workspace_id = $1 and status = 'current' limit 1";
    if let Some(id) = sqlx::query_scalar(find)
        .bind(workspace_id)
        .fetch_optional(&mut *conn)
        .await?
    {
        return Ok(id);
    }
    let country: Option<String> =
        sqlx::query_scalar("select country_code from workspace where id = $1")
            .bind(workspace_id)
            .fetch_optional(&mut *conn)
            .await?;
    let Some(country) = country else {
        return Err(ApiError::not_found("Finish setting up your institution first.").into());
    };
    let today = workspace_now::today(conn, workspace_id).await?;
    let span = year_containing(&country, &today).ok_or(ApiError::Internal)?;
    let id = Uuid::new_v4().to_string();
    let made: Option<String> = sqlx::query_scalar(
        "insert into academic_year (id, workspace_id, name, start_date, end_date, status, working_week, saturday_off, created_at, updated_at)
         select $1, w.id, $2, $3::date, $4::date, 'current', w.working_week, w.saturday_off,
                now() at time zone 'utc', now() at time zone 'utc'
           from workspace w where w.id = $5
         on conflict do nothing
         returning id",
    )
    .bind(&id)
    .bind(&span.name)
    .bind(&span.start_date)
    .bind(&span.end_date)
    .bind(workspace_id)
    .fetch_optional(&mut *conn)
    .await?;
    if made.is_some() {
        sqlx::query(
            "insert into academic_year_event (id, academic_year_id, workspace_id, action, reason, actor_id, actor_name, created_at)
             values ($1, $2, $3, 'created', 'Started automatically', '', 'Slatepencil', now() at time zone 'utc')",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&id)
        .bind(workspace_id)
        .execute(&mut *conn)
        .await?;
        return Ok(id);
    }
    sqlx::query_scalar(find)
        .bind(workspace_id)
        .fetch_optional(conn)
        .await?
        .ok_or_else(|| ApiError::Internal.into())
}
