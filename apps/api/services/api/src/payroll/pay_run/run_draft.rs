//! Writing the payslips of a new draft run: basic pay, the salary version's lines, the unpaid
//! leave the month holds back and the approved claims it settles.

use std::collections::HashMap;

use domain_finance::payroll::{
    Claim, Component, ComponentKind, PayPeriod, draft_payslip, month_range, per_diem,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::error::AppError;
use crate::payroll::{
    pay::salary::active_at,
    shared::{Person, calendar, fit},
};

/// The days of unpaid leave the month holds back, per member of staff. A leave that touches the
/// month counts in full.
async fn unpaid_days(
    conn: &mut PgConnection,
    workspace: &str,
    (from, to): (&str, &str),
    staff: &[String],
) -> Result<HashMap<String, i64>, sqlx::Error> {
    Ok(sqlx::query_as::<_, (String, i64)>(
        "select r.staff_id, coalesce(sum(r.days), 0)::bigint
           from leave_request r join leave_type t on t.id = r.type_id
          where r.workspace_id = $1 and r.status = 'approved' and t.paid = false
            and r.staff_id = any($2) and r.from_date <= $4::date and r.to_date >= $3::date
          group by r.staff_id",
    )
    .bind(workspace)
    .bind(staff)
    .bind(from)
    .bind(to)
    .fetch_all(conn)
    .await?
    .into_iter()
    .collect())
}

/// The approved claims waiting to be settled, per member of staff, oldest first.
async fn open_claims(
    conn: &mut PgConnection,
    workspace: &str,
    staff: &[String],
) -> Result<HashMap<String, Vec<Claim>>, sqlx::Error> {
    let rows: Vec<(String, String, String, i32)> = sqlx::query_as(
        "select staff_id, id, label, amount from reimbursement
          where workspace_id = $1 and status = 'approved' and staff_id = any($2) order by date, id",
    )
    .bind(workspace)
    .bind(staff)
    .fetch_all(conn)
    .await?;
    let mut by_staff: HashMap<String, Vec<Claim>> = HashMap::new();
    for (staff_id, id, label, amount) in rows {
        by_staff.entry(staff_id).or_default().push(Claim {
            id,
            label,
            amount: i64::from(amount),
        });
    }
    Ok(by_staff)
}

/// Writes the payslips of `run` for everyone still on the books with a salary version that
/// covers the month.
pub(in crate::payroll) async fn write(
    conn: &mut PgConnection,
    workspace: &str,
    run: &str,
    period: &PayPeriod,
) -> Result<(), AppError> {
    let (from, to) = month_range(period);
    let week = calendar(conn, workspace).await?;
    let mut active = active_at(conn, workspace, &to).await?;
    let ids: Vec<String> = active.keys().cloned().collect();
    if ids.is_empty() {
        return Ok(());
    }
    let people: Vec<Person> = sqlx::query_as(
        "select id, first_name, last_name from staff_member
          where workspace_id = $1 and id = any($2) and status <> 'left'",
    )
    .bind(workspace)
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?;
    let unpaid = unpaid_days(conn, workspace, (&from, &to), &ids).await?;
    let mut claims = open_claims(conn, workspace, &ids).await?;
    let mut slips: [Vec<String>; 2] = Default::default();
    let mut totals: [Vec<i32>; 3] = Default::default();
    let mut lines: [Vec<String>; 6] = Default::default();
    let mut amounts: Vec<i32> = Vec::new();
    for person in &people {
        let Some((version, parts)) = active.remove(&person.id) else {
            continue;
        };
        let components: Vec<Component> = parts
            .iter()
            .map(|p| Component {
                kind: if p.kind == "allowance" {
                    ComponentKind::Allowance
                } else {
                    ComponentKind::Deduction
                },
                label: p.label.clone(),
                amount: i64::from(p.amount),
            })
            .collect();
        let basic = i64::from(version.basic_amount);
        let draft = draft_payslip(
            basic,
            &components,
            unpaid.get(&person.id).copied().unwrap_or(0),
            per_diem(basic, &week, period),
            &claims.remove(&person.id).unwrap_or_default(),
        );
        let slip = Uuid::new_v4().to_string();
        slips[0].push(slip.clone());
        slips[1].push(person.id.clone());
        totals[0].push(fit(draft.totals.gross)?);
        totals[1].push(fit(draft.totals.deductions)?);
        totals[2].push(fit(draft.totals.net)?);
        for line in draft.lines {
            lines[0].push(Uuid::new_v4().to_string());
            lines[1].push(slip.clone());
            lines[2].push(line.kind.as_str().to_owned());
            lines[3].push(line.label);
            lines[4].push(line.claim_id.unwrap_or_default());
            amounts.push(fit(line.amount)?);
        }
    }
    insert(conn, workspace, run, (&slips, &totals)).await?;
    sqlx::query(
        "insert into payslip_line (id, workspace_id, slip_id, kind, label, amount, claim_id)
         select u.id, $1, u.slip, u.kind, u.label, u.amount, nullif(u.claim, '')
           from unnest($2::text[], $3::text[], $4::text[], $5::text[], $6::int[], $7::text[])
                as u(id, slip, kind, label, amount, claim)",
    )
    .bind(workspace)
    .bind(&lines[0])
    .bind(&lines[1])
    .bind(&lines[2])
    .bind(&lines[3])
    .bind(&amounts)
    .bind(&lines[4])
    .execute(conn)
    .await?;
    Ok(())
}

async fn insert(
    conn: &mut PgConnection,
    workspace: &str,
    run: &str,
    (slips, totals): (&[Vec<String>; 2], &[Vec<i32>; 3]),
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into payslip (id, workspace_id, run_id, staff_id, gross, deductions, net)
         select u.id, $1, $2, u.staff, u.gross, u.deductions, u.net
           from unnest($3::text[], $4::text[], $5::int[], $6::int[], $7::int[])
                as u(id, staff, gross, deductions, net)",
    )
    .bind(workspace)
    .bind(run)
    .bind(&slips[0])
    .bind(&slips[1])
    .bind(&totals[0])
    .bind(&totals[1])
    .bind(&totals[2])
    .execute(conn)
    .await?;
    Ok(())
}
