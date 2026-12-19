//! Putting an award to work on a student's charges, and taking it back.
//!
//! An award takes money off charges through the same fee lines the fees module bills, never a
//! second ledger. The functions here take the connection of the caller's transaction, so what an
//! award did and the change that asked for it commit or roll back together. The fees module calls
//! [`sync_students`], [`release_charge`] and [`assert_not_funded`].

use api_contract::ApiError;
use domain_core::text::escape_braces;
use domain_finance::scholarships::{
    Kind, Plan, PlanCharge, PlanLimits, PlannedAdjustment, SkippedCharge, plan_adjustments,
};
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::error::AppError;
use crate::scholarships::model::{AwardRow, SchemeRow};

/// What an award did to a student's charges in one step.
#[derive(Debug, Clone)]
pub(crate) struct Application {
    /// Money taken off, charge by charge.
    pub(crate) planned: Vec<PlannedAdjustment>,
    /// Charges left alone because they carry a concession of their own.
    pub(crate) skipped: Vec<SkippedCharge>,
    /// What the award would take off if the budget had no end.
    pub(crate) wanted: i64,
    /// What the budget has left, or `None` without a budget.
    pub(crate) room: Option<i64>,
}

/// The note a charge carries while a scholarship takes money off it.
fn concession_note(scheme_name: &str) -> String {
    format!("Scholarship: {scheme_name}")
}

/// Everything a scheme's awards take off charges now.
pub(crate) async fn awarded_by_scheme(
    conn: &mut PgConnection,
    scheme_id: &str,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "select coalesce(sum(d.amount), 0)::bigint
           from scholarship_adjustment d join scholarship_award w on w.id = d.award_id
          where w.scheme_id = $1 and d.reversed_at is null",
    )
    .bind(scheme_id)
    .fetch_one(conn)
    .await
}

async fn awarded_by_award(conn: &mut PgConnection, award_id: &str) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "select coalesce(sum(amount), 0)::bigint from scholarship_adjustment
          where award_id = $1 and reversed_at is null",
    )
    .bind(award_id)
    .fetch_one(conn)
    .await
}

#[derive(Debug, Clone, FromRow)]
struct ChargeRow {
    id: String,
    student_id: String,
    name: String,
    due_date: String,
    amount: i64,
    discount: i64,
    paid: i64,
    covered: bool,
}

/// A charge held for the transaction, with the student it belongs to.
#[derive(Debug, Clone)]
pub(in crate::scholarships) struct Held {
    student_id: String,
    charge: PlanCharge,
}

/// The charges of some students, held until the transaction ends, with what each has had paid and
/// whether a scholarship already takes money off it. They are held in id order, as a payment holds
/// them, so two requests that touch the same charges cannot wait on each other.
async fn locked_charges(
    conn: &mut PgConnection,
    workspace_id: &str,
    student_ids: &[String],
) -> Result<Vec<Held>, sqlx::Error> {
    if student_ids.is_empty() {
        return Ok(Vec::new());
    }
    sqlx::query_scalar::<_, String>(
        "select id from fee_charge where workspace_id = $1 and student_id = any($2) order by id for update",
    )
    .bind(workspace_id)
    .bind(student_ids)
    .fetch_all(&mut *conn)
    .await?;
    let rows: Vec<ChargeRow> = sqlx::query_as(
        "select c.id, c.student_id, c.name, c.due_date::text as due_date, c.amount, c.discount,
                coalesce((select sum(l.amount) from fee_payment_line l join fee_payment p on p.id = l.payment_id
                           where l.charge_id = c.id and p.voided_at is null), 0)::bigint as paid,
                exists (select 1 from scholarship_adjustment a where a.charge_id = c.id and a.reversed_at is null) as covered
           from fee_charge c where c.workspace_id = $1 and c.student_id = any($2)",
    )
    .bind(workspace_id)
    .bind(student_ids)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| Held {
            student_id: row.student_id,
            charge: PlanCharge {
                id: row.id,
                name: row.name,
                due_date: row.due_date,
                amount: row.amount,
                discount: row.discount,
                paid: row.paid,
                covered: row.covered,
            },
        })
        .collect())
}

/// Applies an approved award to its student's charges: takes what the plan says off each one, keeps
/// a row for each, and writes the discount on the charge itself. The scheme row must be held first,
/// so the budget and seats are counted by one request at a time.
pub(in crate::scholarships) async fn apply_award(
    conn: &mut PgConnection,
    award: &AwardRow,
    scheme: &SchemeRow,
    charges: Option<&[Held]>,
) -> Result<Application, sqlx::Error> {
    let own;
    let held = if let Some(charges) = charges {
        charges
    } else {
        own = locked_charges(
            conn,
            &award.workspace_id,
            std::slice::from_ref(&award.student_id),
        )
        .await?;
        &own
    };
    let mine: Vec<PlanCharge> = held
        .iter()
        .filter(|h| h.student_id == award.student_id)
        .map(|h| h.charge.clone())
        .collect();
    let fixed = scheme.kind == "fixed";
    let given = if fixed {
        awarded_by_award(conn, &award.id).await?
    } else {
        0
    };
    let spent = if scheme.budget.is_some() {
        awarded_by_scheme(conn, &scheme.id).await?
    } else {
        0
    };
    let terms = scheme.terms();
    let allowance = (terms.kind == Kind::Fixed).then(|| (scheme.value - given).max(0));
    let room = scheme.budget.map(|budget| (budget - spent).max(0));
    let wanted = plan_adjustments(
        &terms,
        &mine,
        PlanLimits {
            allowance,
            room: None,
        },
    )
    .planned
    .iter()
    .map(|one| one.amount)
    .sum();
    let Plan { planned, skipped } = plan_adjustments(&terms, &mine, PlanLimits { allowance, room });

    for one in &planned {
        sqlx::query(
            "insert into scholarship_adjustment (id, workspace_id, award_id, charge_id, charge_name, charge_due_date, amount, applied_at)
             values ($1, $2, $3, $4, $5, $6::date, $7, now() at time zone 'utc')",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&award.workspace_id)
        .bind(&award.id)
        .bind(&one.charge_id)
        .bind(&one.charge_name)
        .bind(&one.charge_due_date)
        .bind(one.amount)
        .execute(&mut *conn)
        .await?;
        sqlx::query(
            "update fee_charge set discount = $2, discount_note = $3, updated_at = now() at time zone 'utc' where id = $1",
        )
        .bind(&one.charge_id)
        .bind(one.amount)
        .bind(concession_note(&scheme.name))
        .execute(&mut *conn)
        .await?;
    }
    Ok(Application {
        planned,
        skipped,
        wanted,
        room,
    })
}

#[derive(FromRow)]
struct ApprovedAward {
    award: String,
    scheme: String,
    student: String,
}

/// Puts every approved award of these students to work on charges that no scholarship covers yet,
/// for the moment fees are raised against them. A charge that carries a concession is left as it
/// is.
///
/// # Errors
///
/// The database error; the caller's transaction should roll back with it.
pub(crate) async fn sync_students(
    conn: &mut PgConnection,
    workspace_id: &str,
    student_ids: &[String],
) -> Result<(), AppError> {
    if student_ids.is_empty() {
        return Ok(());
    }
    let awards: Vec<ApprovedAward> = sqlx::query_as(
        "select a.id as award, a.scheme_id as scheme, a.student_id as student
           from scholarship_award a join scholarship_scheme s on s.id = a.scheme_id
          where a.workspace_id = $1 and a.status = 'approved' and a.student_id = any($2)
          order by s.id, a.id",
    )
    .bind(workspace_id)
    .bind(student_ids)
    .fetch_all(&mut *conn)
    .await?;
    if awards.is_empty() {
        return Ok(());
    }
    // Each scheme is held while its awards are applied, so the budget is counted one at a time.
    let mut held: Vec<&String> = awards.iter().map(|a| &a.scheme).collect();
    held.sort();
    held.dedup();
    sqlx::query_scalar::<_, String>(
        "select id from scholarship_scheme where id = any($1) order by id for update",
    )
    .bind(held.iter().map(|id| id.as_str()).collect::<Vec<_>>())
    .fetch_all(&mut *conn)
    .await?;
    let mut charges = locked_charges(conn, workspace_id, student_ids).await?;
    for one in &awards {
        let award = AwardRow {
            id: one.award.clone(),
            workspace_id: workspace_id.to_owned(),
            scheme_id: one.scheme.clone(),
            student_id: one.student.clone(),
            status: "approved".to_owned(),
            raised_by_id: None,
        };
        let scheme: SchemeRow = sqlx::query_as(
            "select id, name, kind, value, charge_names, valid_from::text as valid_from,
                    valid_to::text as valid_to, budget, seats, status
               from scholarship_scheme where id = $1",
        )
        .bind(&one.scheme)
        .fetch_one(&mut *conn)
        .await?;
        let application = apply_award(conn, &award, &scheme, Some(&charges)).await?;
        // The charges now carry a scholarship, so the next award of the same student sees them covered.
        for planned in &application.planned {
            if let Some(held) = charges
                .iter_mut()
                .find(|h| h.charge.id == planned.charge_id)
            {
                held.charge.covered = true;
                held.charge.discount = planned.amount;
            }
        }
    }
    Ok(())
}

/// Takes an award's scholarships back off the charges: each charge goes back to the concession it
/// had before, which was none, and the rows stay with the time and the reason they were reversed.
/// Returns how many it reversed.
pub(crate) async fn reverse_award(
    conn: &mut PgConnection,
    award_id: &str,
    reason: &str,
) -> Result<i64, sqlx::Error> {
    let live: Vec<(String, Option<String>, i64)> = sqlx::query_as(
        "select id, charge_id, amount from scholarship_adjustment
          where award_id = $1 and reversed_at is null order by charge_id",
    )
    .bind(award_id)
    .fetch_all(&mut *conn)
    .await?;
    let charge_ids: Vec<&str> = live
        .iter()
        .filter_map(|(_, charge, _)| charge.as_deref())
        .collect();
    if !charge_ids.is_empty() {
        sqlx::query_scalar::<_, String>(
            "select id from fee_charge where id = any($1) order by id for update",
        )
        .bind(&charge_ids)
        .fetch_all(&mut *conn)
        .await?;
    }
    for (id, charge, amount) in &live {
        if let Some(charge) = charge {
            sqlx::query(
                "update fee_charge set discount = 0, discount_note = '', updated_at = now() at time zone 'utc'
                  where id = $1 and discount = $2",
            )
            .bind(charge)
            .bind(amount)
            .execute(&mut *conn)
            .await?;
        }
        sqlx::query(
            "update scholarship_adjustment set reversed_at = now() at time zone 'utc', reversed_for = $2 where id = $1",
        )
        .bind(id)
        .bind(reason)
        .execute(&mut *conn)
        .await?;
    }
    Ok(i64::try_from(live.len()).unwrap_or(i64::MAX))
}

/// A charge that is about to be removed lets go of the scholarship on it, keeping the history.
///
/// # Errors
///
/// The database error.
pub(crate) async fn release_charge(
    conn: &mut PgConnection,
    charge_id: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update scholarship_adjustment set reversed_at = now() at time zone 'utc', reversed_for = 'The charge was removed.'
          where charge_id = $1 and reversed_at is null",
    )
    .bind(charge_id)
    .execute(conn)
    .await?;
    Ok(())
}

/// Refuses to change the amount or the concession of a charge while a scholarship takes money off
/// it: the discount is the scholarship's, and the award is where it is taken back.
///
/// # Errors
///
/// 409 naming the scholarship, or the database error.
pub(crate) async fn assert_not_funded(
    conn: &mut PgConnection,
    charge_id: &str,
) -> Result<(), AppError> {
    let funded: Option<String> = sqlx::query_scalar(
        "select s.name from scholarship_adjustment d
           join scholarship_award w on w.id = d.award_id
           join scholarship_scheme s on s.id = w.scheme_id
          where d.charge_id = $1 and d.reversed_at is null limit 1",
    )
    .bind(charge_id)
    .fetch_optional(conn)
    .await?;
    match funded {
        Some(name) => Err(ApiError::conflict(
            "charge-funded",
            format!(
                "The scholarship {} takes money off this charge. Take the award back before changing its amount or its concession.",
                escape_braces(&name)
            ),
        )
        .into()),
        None => Ok(()),
    }
}
