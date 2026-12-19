//! Scholarships in the books: what an award takes off bills is posted as the award's own entry, and
//! again, as the difference, when the award is applied to more charges or taken back.

use sqlx::PgConnection;

use crate::ledger::{
    documents::state::{Counts, Spec, Target, sync},
    entry::books::Books,
};
use crate::{accounting::events::local_day, error::AppError, extract::access::Access};
use domain_finance::ledger::Net;

pub(in crate::ledger) const AWARDS: Spec = Spec {
    kind: "scholarship.award",
    policy: "scholarships.v1",
};

/// Brings the books in step with these awards.
///
/// # Errors
///
/// A bug in the amounts, a key used for other figures, or the database error.
pub(in crate::ledger) async fn reconcile(
    conn: &mut PgConnection,
    books: &Books,
    award_ids: &[String],
) -> Result<Counts, AppError> {
    if award_ids.is_empty() {
        return Ok(Counts::default());
    }
    let rows: Vec<(String, i64, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select a.award_id,
                coalesce(sum(a.amount) filter (where a.reversed_at is null), 0)::int8,
                min({day})
           from scholarship_adjustment a join workspace w on w.id = a.workspace_id
          where a.workspace_id = $1 and a.award_id = any($2)
          group by a.award_id order by a.award_id",
        day = local_day("a.applied_at")
    )))
    .bind(&books.workspace)
    .bind(award_ids)
    .fetch_all(&mut *conn)
    .await?;
    let mut targets: Vec<Target> = award_ids
        .iter()
        .filter(|id| !rows.iter().any(|(held, _, _)| held == *id))
        .map(|id| Target {
            id: id.clone(),
            net: Net::new(),
            first_day: books.today.clone(),
            memo: "Scholarship award".to_owned(),
        })
        .collect();
    targets.extend(rows.into_iter().map(|(id, funded, first_day)| Target {
        id,
        net: Net::scholarship(funded),
        first_day,
        memo: "Scholarship award".to_owned(),
    }));
    sync(conn, books, AWARDS, targets).await
}

/// Awards were applied to charges or taken back: the books follow.
///
/// Call it as the last step before the commit.
///
/// # Errors
///
/// A bug in the amounts, a key used for other figures, or the database error.
pub async fn awards_changed(
    conn: &mut PgConnection,
    access: &Access,
    award_ids: &[String],
) -> Result<(), AppError> {
    let books = Books::open(conn, access).await?;
    reconcile(conn, &books, award_ids).await?;
    Ok(())
}
