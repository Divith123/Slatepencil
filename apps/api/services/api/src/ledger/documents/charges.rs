//! Bills in the books: a charge posts when it is raised and again, as the difference, whenever it
//! is changed or removed.
//!
//! The books hold a charge as the amount earned, what the student owes after a concession of the
//! office's own, and that concession. A scholarship's share is the award's, so it is posted with
//! the award ([`crate::ledger::documents::awards`]) and left out here.

use sqlx::PgConnection;

use crate::ledger::{
    documents::awards,
    documents::state::{Counts, Spec, Target, sync},
    entry::books::Books,
};
use crate::{accounting::events::local_day, error::AppError, extract::access::Access};
use domain_finance::ledger::Net;

/// Which charges to bring in step with the books.
#[derive(Debug, Clone, Copy)]
pub enum Scope<'a> {
    /// All the charges of these students.
    Students(&'a [String]),
    /// One charge.
    Charge(&'a str),
    /// These charges.
    Ids(&'a [String]),
}

pub(in crate::ledger) const CHARGES: Spec = Spec {
    kind: "fee.charge",
    policy: "fees.v1",
};

#[derive(sqlx::FromRow)]
struct Facts {
    id: String,
    name: String,
    amount: i64,
    discount: i64,
    funded: i64,
    day: String,
}

fn filter(scope: Scope<'_>) -> (Vec<String>, Vec<String>) {
    match scope {
        Scope::Students(students) => (students.to_vec(), Vec::new()),
        Scope::Charge(id) => (Vec::new(), vec![id.to_owned()]),
        Scope::Ids(ids) => (Vec::new(), ids.to_vec()),
    }
}

async fn facts(
    conn: &mut PgConnection,
    workspace: &str,
    scope: Scope<'_>,
) -> Result<Vec<Facts>, sqlx::Error> {
    let (students, ids) = filter(scope);
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select c.id, c.name, c.amount, c.discount,
                coalesce((select sum(a.amount) from scholarship_adjustment a
                           where a.charge_id = c.id and a.reversed_at is null), 0)::int8 as funded,
                {day} as day
           from fee_charge c join workspace w on w.id = c.workspace_id
          where c.workspace_id = $1 and (c.student_id = any($2) or c.id = any($3))
          order by c.id",
        day = local_day("c.created_at")
    )))
    .bind(workspace)
    .bind(&students)
    .bind(&ids)
    .fetch_all(conn)
    .await
}

async fn awards_touching(
    conn: &mut PgConnection,
    workspace: &str,
    scope: Scope<'_>,
) -> Result<Vec<String>, sqlx::Error> {
    let (students, ids) = filter(scope);
    sqlx::query_scalar(
        "select distinct d.award_id from scholarship_adjustment d
           join fee_charge c on c.id = d.charge_id
          where c.workspace_id = $1 and (c.student_id = any($2) or c.id = any($3))
          order by d.award_id",
    )
    .bind(workspace)
    .bind(&students)
    .bind(&ids)
    .fetch_all(conn)
    .await
}

/// Brings the books in step with these charges and the awards that take money off them.
///
/// # Errors
///
/// A bug in the amounts, a key used for other figures, or the database error.
pub(in crate::ledger) async fn reconcile(
    conn: &mut PgConnection,
    books: &Books,
    scope: Scope<'_>,
) -> Result<Counts, AppError> {
    let charges = facts(conn, &books.workspace, scope).await?;
    let targets = charges
        .into_iter()
        .map(|c| Target {
            net: Net::charge(c.amount, (c.discount - c.funded).max(0)),
            memo: format!("Charge {}", c.name),
            first_day: c.day,
            id: c.id,
        })
        .collect();
    let mut counts = sync(conn, books, CHARGES, targets).await?;
    let awards = awards_touching(conn, &books.workspace, scope).await?;
    counts += awards::reconcile(conn, books, &awards).await?;
    Ok(counts)
}

/// Charges were raised for, or changed on, these students or this one charge: the books follow.
///
/// Call it as the last step before the commit, so the ledger's lock is held for as short a time as
/// possible and is always taken after the rows the request itself locked.
///
/// # Errors
///
/// A bug in the amounts, a key used for other figures, or the database error.
pub async fn charges_changed(
    conn: &mut PgConnection,
    access: &Access,
    scope: Scope<'_>,
) -> Result<(), AppError> {
    let books = Books::open(conn, access).await?;
    reconcile(conn, &books, scope).await?;
    Ok(())
}

/// The awards that take money off a charge, read before the charge is removed.
///
/// # Errors
///
/// The database error.
pub async fn awards_of_charge(
    conn: &mut PgConnection,
    access: &Access,
    charge_id: &str,
) -> Result<Vec<String>, AppError> {
    Ok(awards_touching(conn, &access.workspace_id, Scope::Charge(charge_id)).await?)
}

/// What leaves the books when students are deleted: their charges, and the awards that funded or
/// were raised for them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Leaving {
    /// The students' charges.
    pub charges: Vec<String>,
    /// The awards to bring in step once the students are gone.
    pub awards: Vec<String>,
}

/// The charges and awards that deleting these students takes with them, read before they are
/// deleted. Pass the result to [`charges_removed`] after the delete.
///
/// # Errors
///
/// The database error.
pub async fn charges_of_students(
    conn: &mut PgConnection,
    access: &Access,
    students: &[String],
) -> Result<Leaving, AppError> {
    let workspace = access.workspace_id.as_str();
    let charges = sqlx::query_scalar(
        "select id from fee_charge where workspace_id = $1 and student_id = any($2) order by id",
    )
    .bind(workspace)
    .bind(students)
    .fetch_all(&mut *conn)
    .await?;
    let awards = sqlx::query_scalar(
        "select id from (
            select a.id from scholarship_award a where a.workspace_id = $1 and a.student_id = any($2)
            union
            select d.award_id from scholarship_adjustment d join fee_charge c on c.id = d.charge_id
             where c.workspace_id = $1 and c.student_id = any($2)) x order by id",
    )
    .bind(workspace)
    .bind(students)
    .fetch_all(conn)
    .await?;
    Ok(Leaving { charges, awards })
}

/// Charges were removed (a student left the register, a charge nobody had paid was deleted): what
/// the books held for them is taken out, and the awards that funded them follow.
///
/// # Errors
///
/// A bug in the amounts, a key used for other figures, or the database error.
pub async fn charges_removed(
    conn: &mut PgConnection,
    access: &Access,
    charge_ids: &[String],
    awards: &[String],
) -> Result<(), AppError> {
    if charge_ids.is_empty() && awards.is_empty() {
        return Ok(());
    }
    let books = Books::open(conn, access).await?;
    close(conn, &books, charge_ids).await?;
    awards::reconcile(conn, &books, awards).await?;
    Ok(())
}

pub(in crate::ledger) async fn close(
    conn: &mut PgConnection,
    books: &Books,
    charge_ids: &[String],
) -> Result<Counts, AppError> {
    let targets = charge_ids
        .iter()
        .map(|id| Target {
            id: id.clone(),
            net: Net::new(),
            first_day: books.today.clone(),
            memo: "Charge removed".to_owned(),
        })
        .collect();
    sync(conn, books, CHARGES, targets).await
}
