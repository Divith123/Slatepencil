//! The reads and checks every payroll route shares.

use api_contract::ApiError;
use domain_finance::payroll::{PayCalendar, staff_name};
use sqlx::PgConnection;

use crate::{error::AppError, extract::access::Access};

/// The sentence for an amount the stored whole number cannot hold.
pub(super) const AMOUNT_SAID: &str = "Give the amount as a whole number of minor units.";

/// The sentence for a date that has the shape of one but is not a day.
pub(super) const DATE_SAID: &str = "Use a date written as YYYY-MM-DD.";

/// The person a payroll route is about.
#[derive(sqlx::FromRow)]
pub(super) struct Person {
    pub(super) id: String,
    first_name: String,
    last_name: String,
}

impl Person {
    pub(super) fn name(&self) -> String {
        staff_name(&self.first_name, &self.last_name)
    }
}

/// Refuses text that has the shape of a day but names none (the legacy let it reach the database
/// and answered 500).
///
/// # Errors
///
/// 400 with the date sentence.
pub(super) fn real_day(text: &str) -> Result<(), ApiError> {
    if domain_core::calendar::is_day(text) && !text.starts_with("0000") {
        Ok(())
    } else {
        Err(ApiError::invalid(DATE_SAID))
    }
}

/// A money amount as the column holds it. The legacy let a larger one reach the database and
/// answered 500.
///
/// # Errors
///
/// 400 with the amount sentence.
pub(super) fn fit(amount: i64) -> Result<i32, ApiError> {
    i32::try_from(amount).map_err(|_| ApiError::invalid(AMOUNT_SAID))
}

/// The institution's currency, `USD` when it has none on file.
pub(super) async fn currency(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<String, sqlx::Error> {
    let found: Option<String> = sqlx::query_scalar("select currency from workspace where id = $1")
        .bind(workspace)
        .fetch_optional(conn)
        .await?;
    Ok(found.unwrap_or_else(|| "USD".to_owned()))
}

/// The days the institution works.
pub(super) async fn calendar(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<PayCalendar, sqlx::Error> {
    let row: Option<(sqlx::types::Json<Vec<String>>, String)> =
        sqlx::query_as("select working_week, saturday_off from workspace where id = $1")
            .bind(workspace)
            .fetch_optional(conn)
            .await?;
    Ok(
        row.map_or_else(PayCalendar::default, |(week, saturday_off)| PayCalendar {
            working_week: week.0,
            saturday_off,
        }),
    )
}

/// A member of staff of this institution.
///
/// # Errors
///
/// 404 "That person is not on the staff list."
pub(super) async fn staff_row(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<Person, AppError> {
    sqlx::query_as(
        "select id, first_name, last_name from staff_member where id = $1 and workspace_id = $2",
    )
    .bind(id)
    .bind(workspace)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| ApiError::not_found("That person is not on the staff list.").into())
}

/// The staff record the signed-in account stands behind, found by the address both carry; `None`
/// when the account signs in without being on the staff list, as an owner may.
pub(super) async fn own_staff(
    conn: &mut PgConnection,
    access: &Access,
) -> Result<Option<Person>, sqlx::Error> {
    let email: Option<String> = sqlx::query_scalar(r#"select email from "user" where id = $1"#)
        .bind(&access.user.id)
        .fetch_optional(&mut *conn)
        .await?;
    let key = email.unwrap_or_default().trim().to_lowercase();
    if key.is_empty() {
        return Ok(None);
    }
    sqlx::query_as(
        "select id, first_name, last_name from staff_member where workspace_id = $1 and lower(email) = $2 limit 1",
    )
    .bind(&access.workspace_id)
    .bind(&key)
    .fetch_optional(conn)
    .await
}
