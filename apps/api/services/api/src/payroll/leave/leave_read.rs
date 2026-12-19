//! Reading leave: the kinds, the asks and the balances.

use std::collections::HashMap;

use domain_finance::payroll::days_left;
use sqlx::PgConnection;

use crate::payroll::model::{LeaveBalance, LeaveRequest, LeaveRequestRow, LeaveType, leave_select};

/// The kinds of leave the institution grants, by name.
pub(in crate::payroll) async fn types(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<Vec<LeaveType>, sqlx::Error> {
    sqlx::query_as(
        "select id, name, paid, days_per_year from leave_type where workspace_id = $1 order by name, id",
    )
    .bind(workspace)
    .fetch_all(conn)
    .await
}

/// One kind of leave of this institution.
pub(in crate::payroll) async fn one_type(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<Option<LeaveType>, sqlx::Error> {
    sqlx::query_as(
        "select id, name, paid, days_per_year from leave_type where id = $1 and workspace_id = $2",
    )
    .bind(id)
    .bind(workspace)
    .fetch_optional(conn)
    .await
}

/// The asks a filter names, newest first. `filter` is a constant `where` clause over `r`; `binds`
/// are its parameters from `$1`.
pub(in crate::payroll) async fn requests(
    conn: &mut PgConnection,
    filter: &str,
    binds: &[&str],
    limit: i64,
    offset: i64,
) -> Result<Vec<LeaveRequest>, sqlx::Error> {
    let sql = format!(
        "{} where {filter} order by r.created_at desc, r.id limit ${} offset ${}",
        leave_select(),
        binds.len() + 1,
        binds.len() + 2
    );
    let mut query = sqlx::query_as::<_, LeaveRequestRow>(sqlx::AssertSqlSafe(sql));
    for bind in binds {
        query = query.bind(*bind);
    }
    let rows = query.bind(limit).bind(offset).fetch_all(conn).await?;
    Ok(rows.into_iter().map(LeaveRequest::from).collect())
}

/// One ask of this institution.
pub(in crate::payroll) async fn request(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<Option<LeaveRequest>, sqlx::Error> {
    let found = requests(
        conn,
        "r.workspace_id = $1 and r.id = $2",
        &[workspace, id],
        1,
        0,
    )
    .await?;
    Ok(found.into_iter().next())
}

/// The balances one person holds for one year, every kind on file included.
pub(in crate::payroll) async fn balances(
    conn: &mut PgConnection,
    workspace: &str,
    staff: &str,
    year: i64,
) -> Result<Vec<LeaveBalance>, sqlx::Error> {
    let kinds = types(conn, workspace).await?;
    let grants: HashMap<String, i32> = sqlx::query_as::<_, (String, i32)>(
        "select type_id, days from leave_entitlement where workspace_id = $1 and staff_id = $2 and year = $3",
    )
    .bind(workspace)
    .bind(staff)
    .bind(i32::try_from(year).unwrap_or_default())
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .collect();
    let taken: HashMap<String, i64> = sqlx::query_as::<_, (String, i64)>(
        "select type_id, coalesce(sum(days), 0)::bigint from leave_request
          where workspace_id = $1 and staff_id = $2 and status = 'approved'
            and from_date >= ($3 || '-01-01')::date and from_date <= ($3 || '-12-31')::date
          group by type_id",
    )
    .bind(workspace)
    .bind(staff)
    .bind(format!("{year:04}"))
    .fetch_all(conn)
    .await?
    .into_iter()
    .collect();
    Ok(kinds
        .into_iter()
        .map(|kind| {
            let granted = i64::from(grants.get(&kind.id).copied().unwrap_or(kind.days_per_year));
            let spent = taken.get(&kind.id).copied().unwrap_or(0);
            LeaveBalance {
                type_id: kind.id,
                type_name: kind.name,
                paid: kind.paid,
                granted,
                taken: spent,
                left: days_left(granted, spent),
            }
        })
        .collect())
}
