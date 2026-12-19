//! Canteen wallets in the books.
//!
//! The wallet's own ledger says what moved; the books follow each movement once. Money paid in is
//! cash or bank money the canteen holds for the student, a purchase turns what it holds into sales,
//! a refund turns it back, and a correction goes through the suspense account until somebody
//! explains it. The books' wallet account therefore always equals the sum of the wallets.
//!
//! Keys: `canteen.topup:<line>`, `canteen.order:<order>`, `canteen.plan:<enrolment>`,
//! `canteen.refund:<order or enrolment>` and `canteen.adjust:<line>`.

use domain_finance::ledger::Net;
use persistence::ledger::Posted;
use sqlx::PgConnection;

use crate::ledger::{
    entry::books::Books,
    entry::draft::{Fact, is_source_id, post_once},
};
use crate::{error::AppError, extract::access::Access};

const POLICY: &str = "canteen.v1";

/// A movement of a wallet as the books need it.
#[derive(Debug, sqlx::FromRow)]
pub(in crate::ledger) struct Movement {
    id: String,
    kind: String,
    delta: i64,
    day: String,
    order_id: Option<String>,
    enrolment_id: Option<String>,
    method: Option<String>,
}

pub(in crate::ledger) async fn movements(
    conn: &mut PgConnection,
    workspace: &str,
    (lines, orders, enrolments): (&[String], &[String], &[String]),
) -> Result<Vec<Movement>, sqlx::Error> {
    sqlx::query_as(
        "select id, kind, delta, day::text as day, order_id, enrolment_id, method
           from canteen_ledger
          where workspace_id = $1 and (id = any($2) or order_id = any($3) or enrolment_id = any($4))
          order by seq",
    )
    .bind(workspace)
    .bind(lines)
    .bind(orders)
    .bind(enrolments)
    .fetch_all(conn)
    .await
}

/// What a movement is called in the books: the kind of document, its id, and the words.
fn document(row: &Movement) -> Option<(&'static str, &str, &'static str)> {
    let order = row.order_id.as_deref();
    let plan = row.enrolment_id.as_deref();
    match row.kind.as_str() {
        "topup" => Some(("canteen.topup", &row.id, "Canteen wallet top-up")),
        "purchase" => order.map(|id| ("canteen.order", id, "Canteen order")),
        "plan" => plan.map(|id| ("canteen.plan", id, "Meal plan")),
        "refund" => order
            .map(|id| ("canteen.refund", id, "Canteen order refunded"))
            .or_else(|| plan.map(|id| ("canteen.refund", id, "Meal plan refunded"))),
        "adjustment" => Some(("canteen.adjust", &row.id, "Canteen wallet correction")),
        _ => None,
    }
}

/// Whether the books can follow this movement: a kind they know, with the amount the wallet's own
/// rules give it.
pub(in crate::ledger) fn is_known(row: &Movement) -> bool {
    document(row).is_some_and(|(kind, id, _)| is_source_id(kind, id))
        && Net::wallet(&row.kind, row.delta, row.method.as_deref()).is_some()
}

pub(in crate::ledger) async fn post_movement(
    conn: &mut PgConnection,
    books: &Books,
    row: &Movement,
) -> Result<Option<Posted>, AppError> {
    let (Some((kind, id, words)), Some(net)) = (
        document(row),
        Net::wallet(&row.kind, row.delta, row.method.as_deref()),
    ) else {
        tracing::error!(line = %row.id, kind = %row.kind, "a wallet movement the books cannot follow");
        return Err(api_contract::ApiError::Internal.into());
    };
    let fact = Fact {
        kind,
        id,
        key: format!("{kind}:{id}"),
        date: &row.day,
        memo: words.to_owned(),
        approval: None,
        actor: None,
        policy: POLICY,
    };
    post_once(conn, books, &fact, &net).await
}

async fn post_all(
    conn: &mut PgConnection,
    access: &Access,
    scope: (&[String], &[String], &[String]),
) -> Result<(), AppError> {
    let books = Books::open(conn, access).await?;
    for row in movements(conn, &books.workspace, scope).await? {
        post_movement(conn, &books, &row).await?;
    }
    Ok(())
}

/// A wallet line was written: the books follow it.
///
/// Call it as the last step before the commit, after the wallet's lock and every row the request
/// itself locks.
///
/// # Errors
///
/// A bug in the amounts, a key used for other figures, or the database error.
pub async fn wallet_line_written(
    conn: &mut PgConnection,
    access: &Access,
    line_id: &str,
) -> Result<(), AppError> {
    post_all(conn, access, (&[line_id.to_owned()], &[], &[])).await
}

/// The wallet lines of an order (its purchase, and its refund when there is one) were written: the
/// books follow them.
///
/// # Errors
///
/// As [`wallet_line_written`].
pub async fn order_written(
    conn: &mut PgConnection,
    access: &Access,
    order_id: &str,
) -> Result<(), AppError> {
    post_all(conn, access, (&[], &[order_id.to_owned()], &[])).await
}

/// The wallet lines of a meal plan (its charge, and its refund when there is one) were written: the
/// books follow them.
///
/// # Errors
///
/// As [`wallet_line_written`].
pub async fn enrolment_written(
    conn: &mut PgConnection,
    access: &Access,
    enrolment_id: &str,
) -> Result<(), AppError> {
    post_all(conn, access, (&[], &[], &[enrolment_id.to_owned()])).await
}
