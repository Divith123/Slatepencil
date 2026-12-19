//! The rules a leave ask must keep: working days, no overlap, the balance.

use api_contract::ApiError;
use domain_finance::payroll::{over_balance, working_days_between};
use sqlx::PgConnection;

use crate::error::AppError;
use crate::payroll::{
    leave::leave_read,
    model::LeaveType,
    shared::{DATE_SAID, calendar},
};

/// The working days inside a leave stretch, counted where the institution works.
///
/// # Errors
///
/// 400 when the leave ends before it starts or holds no working day.
pub(in crate::payroll) async fn count_days(
    conn: &mut PgConnection,
    workspace: &str,
    from: &str,
    to: &str,
) -> Result<i32, AppError> {
    if from > to {
        return Err(ApiError::invalid("The leave cannot end before it starts.").into());
    }
    let week = calendar(conn, workspace).await?;
    let days = working_days_between(&week, from, to).ok_or_else(|| ApiError::invalid(DATE_SAID))?;
    if days == 0 {
        return Err(ApiError::invalid(
            "That stretch holds no working day, so there is no leave to ask.",
        )
        .into());
    }
    i32::try_from(days).map_err(|_| ApiError::invalid("That stretch is too long.").into())
}

/// Refuses a stretch an approved leave already covers, for the same person.
///
/// # Errors
///
/// 409 naming the first day of the leave in the way.
pub(in crate::payroll) async fn refuse_overlap(
    conn: &mut PgConnection,
    workspace: &str,
    staff: &str,
    (from, to): (&str, &str),
    except: Option<&str>,
) -> Result<(), AppError> {
    let clash: Option<String> = sqlx::query_scalar(
        "select from_date::text from leave_request
          where workspace_id = $1 and staff_id = $2 and status = 'approved'
            and from_date <= $4::date and to_date >= $3::date and ($5::text is null or id <> $5)
          limit 1",
    )
    .bind(workspace)
    .bind(staff)
    .bind(from)
    .bind(to)
    .bind(except)
    .fetch_optional(conn)
    .await?;
    match clash {
        Some(day) => Err(ApiError::conflict(
            "leave-overlap",
            format!("An approved leave already covers {day}."),
        )
        .into()),
        None => Ok(()),
    }
}

/// Refuses an approval the granted days cannot carry.
///
/// # Errors
///
/// 409 with the days it would take.
pub(in crate::payroll) async fn refuse_over_balance(
    conn: &mut PgConnection,
    workspace: &str,
    (staff, from_date, days): (&str, &str, i32),
    kind: &LeaveType,
) -> Result<(), AppError> {
    let year: i64 = from_date
        .get(..4)
        .and_then(|y| y.parse().ok())
        .unwrap_or_default();
    let grant: Option<i32> = sqlx::query_scalar(
        "select days from leave_entitlement where workspace_id = $1 and staff_id = $2 and type_id = $3 and year = $4",
    )
    .bind(workspace)
    .bind(staff)
    .bind(&kind.id)
    .bind(i32::try_from(year).unwrap_or_default())
    .fetch_optional(&mut *conn)
    .await?;
    let granted = i64::from(grant.unwrap_or(kind.days_per_year));
    if granted <= 0 {
        return Ok(());
    }
    let balances = leave_read::balances(conn, workspace, staff, year).await?;
    let Some(balance) = balances.iter().find(|b| b.type_id == kind.id) else {
        return Ok(());
    };
    match over_balance(balance.taken, i64::from(days), granted) {
        Some(sentence) => Err(ApiError::conflict("leave-over-balance", sentence).into()),
        None => Ok(()),
    }
}
