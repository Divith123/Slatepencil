//! The backfill rebuilds the books of rows that existed before they were kept, once.

use api::ledger::entry::backfill::{Args, Report, run};
use serde_json::json;

use crate::{finance_kit::A, fixture::Ledgerfx, scenario::the_year};

fn args(apply: bool) -> Args {
    Args {
        workspace: A.to_owned(),
        apply,
        batch: 3,
    }
}

async fn run_it(f: &Ledgerfx, apply: bool) -> Report {
    run(&f.w().app_pool, &args(apply))
        .await
        .map_err(|e| format!("{:?}", e.0))
        .expect("the backfill runs")
}

/// Forgets the books, as if they had never been kept. A session that does not fire triggers is the
/// only way to delete what the database says is never deleted.
async fn forget_the_books(f: &Ledgerfx) {
    let mut conn = f.w().owner.acquire().await.unwrap();
    sqlx::raw_sql(
        "set session_replication_role = replica;
         delete from ledger_provider_event;
         delete from ledger_line;
         delete from ledger_journal;
         delete from ledger_sequence;
         delete from ledger_account;
         delete from outbox_event where topic = 'ledger.posted';
         set session_replication_role = origin;",
    )
    .execute(&mut *conn)
    .await
    .unwrap();
}

pub(crate) async fn the_backfill_rebuilds_the_books_and_does_it_once(f: &Ledgerfx) {
    let w = f.w();
    let _year = the_year(f).await;
    let live = f.nets().await;
    let entries = f.journals().await;
    let footprint = f.footprint().await;

    // After live posting there is nothing to do.
    let nothing = run_it(f, true).await;
    assert_eq!(nothing.posted(), 0, "{nothing:?}");
    assert!(nothing.checks.is_some_and(|c| c.agree()));
    assert_eq!(f.footprint().await, footprint);

    forget_the_books(f).await;
    assert_eq!(f.journals().await, 0);

    // A forecast writes nothing, and says what it would write.
    let forecast = run_it(f, false).await;
    assert!(!forecast.applied && forecast.checks.is_none());
    assert_eq!(
        i64::try_from(forecast.posted()).unwrap(),
        entries,
        "{forecast:?}"
    );
    assert_eq!(f.journals().await, 0, "a forecast keeps nothing");
    assert_eq!(
        w.count("select count(*) from ledger_account").await,
        0,
        "not even the chart"
    );

    let applied = run_it(f, true).await;
    assert_eq!(
        i64::try_from(applied.posted()).unwrap(),
        entries,
        "{applied:?}"
    );
    assert!(applied.checks.is_some_and(|c| c.agree()), "{applied:?}");
    assert_eq!(f.journals().await, entries);
    assert_eq!(
        f.nets().await,
        live,
        "the books rebuilt from the rows say what the live postings said"
    );
    f.the_books_agree("after the backfill").await;
    let phases: Vec<(&str, u64)> = applied.phases.iter().map(|p| (p.name, p.posted)).collect();
    assert!(
        phases
            .iter()
            .filter(|(name, _)| !name.contains("removed"))
            .all(|(_, n)| *n > 0),
        "{phases:?}"
    );
    assert_eq!(applied.phases.iter().map(|p| p.skipped).sum::<u64>(), 0);

    // Once is enough.
    let twice = run_it(f, true).await;
    assert_eq!(twice.posted(), 0, "{twice:?}");
    assert_eq!(f.journals().await, entries);
    assert_eq!(f.nets().await, live);

    // Live posting carries on beside it: a new receipt, a void of an old one, then another run.
    let student = f.student(7).await;
    f.w()
        .charge(A, &student, 7, "Trip", 3_000, "2026-06-01")
        .await;
    let paid = f
        .keyed(
            "/v1/fees/payments",
            &f.accountant,
            "after-backfill-1",
            &json!({"studentId": student, "amount": 3_000, "method": "cash"}),
        )
        .await;
    assert_eq!(paid.status, http::StatusCode::CREATED, "{}", paid.body);
    let old: String = sqlx::query_scalar(
        "select id from fee_payment where voided_at is null and method = 'cash' and amount = 60000",
    )
    .fetch_one(&w.owner)
    .await
    .unwrap();
    let voided = w
        .post(
            &format!("/v1/fees/payments/{old}/void"),
            &f.owner,
            &json!({"reason": "Entered twice"}),
        )
        .await;
    assert_eq!(voided.status, http::StatusCode::OK, "{}", voided.body);
    // The bill added straight to the table is the one row the live code never saw.
    let last = run_it(f, true).await;
    assert_eq!(last.posted(), 1, "{last:?}");
    assert_eq!(f.journals().await, entries + 3);
    assert_eq!(run_it(f, true).await.posted(), 0);
    f.the_books_agree("live postings after a backfill").await;
}
