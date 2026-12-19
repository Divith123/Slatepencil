//! Database-backed proof of the ledger, on a private throwaway PostgreSQL.
//!
//! One `#[tokio::test]` drives named cases against fresh copies of the migrated template, so the
//! cluster is started once and always stopped. Needs the PostgreSQL binaries: put them on `PATH` or
//! set `SLATEPENCIL_PG_BIN` (for example `/opt/homebrew/opt/postgresql@18/bin`).
//!
//! Cases that call the application go through `TenantTx` as the unprivileged application role.
//! Cases that prove the database refuses something on its own write raw SQL, as if the Rust checks
//! did not exist.

#![cfg(feature = "testing")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines,
    clippy::similar_names
)]

use std::collections::BTreeSet;

use domain_finance::ledger::{
    Account, AccountId, AccountKind, Currency, Journal, JournalDraft, JournalId, Line, Money,
    ProviderEventDraft, ReversalDraft, Source, WorkspaceId, account_balance, fold, reverse,
};
use persistence::{
    ledger::{self, PostError, Posted},
    tenant::TenantTx,
    testing::TempPostgres,
};
use serde_json::json;
use sqlx::{PgConnection, PgPool, postgres::PgPoolOptions};

const A: &str = "w-aaaaaaaa";
const B: &str = "w-bbbbbbbb";

/// `(account, currency, debit, credit)`: an account is a short name in the entry's workspace, or a full id.
type RawLine<'a> = (&'a str, &'a str, i64, i64);

struct Env {
    owner: PgPool,
    app: PgPool,
}

fn usd() -> Currency {
    Currency::parse("USD").unwrap()
}

fn acct(ws: &str, name: &str) -> AccountId {
    AccountId::parse(&format!("{ws}:{name}")).unwrap()
}

fn money(minor: i64) -> Money {
    Money::new(minor, usd())
}

fn draft(ws: &str, id: &str, key: &str, minor: i64) -> JournalDraft {
    JournalDraft {
        id: JournalId::parse(id).unwrap(),
        workspace_id: WorkspaceId::new(ws.to_owned()).unwrap(),
        ledger_date: "2026-11-06".to_owned(),
        source: Source {
            kind: "fee.payment".to_owned(),
            id: "pay-1".to_owned(),
        },
        memo: "Receipt R-0001".to_owned(),
        actor: "user-bursar".to_owned(),
        approval: None,
        policy_version: "fees.v1".to_owned(),
        idempotency_key: key.to_owned(),
        reversal_of: None,
        lines: vec![
            Line::debit(acct(ws, "cash"), money(minor)),
            Line::credit(acct(ws, "fees"), money(minor)),
        ],
    }
}

fn entry(ws: &str, id: &str, key: &str, minor: i64) -> Journal {
    draft(ws, id, key, minor).validate().unwrap()
}

fn undo_of(id: &str, key: &str) -> ReversalDraft {
    ReversalDraft {
        id: JournalId::parse(id).unwrap(),
        ledger_date: "2026-11-07".to_owned(),
        idempotency_key: key.to_owned(),
        actor: "user-bursar".to_owned(),
        approval: Some("approval-1".to_owned()),
        policy_version: "fees.v1".to_owned(),
        memo: "Receipt R-0001 voided".to_owned(),
    }
}

async fn seed_workspace(owner: &PgPool, id: &str) {
    let user = format!("u-{id}");
    sqlx::query("insert into \"user\" (id, name, email) values ($1, 'Tester', $2)")
        .bind(&user)
        .bind(format!("{user}@example.test"))
        .execute(owner)
        .await
        .unwrap();
    sqlx::query("insert into workspace (id, user_id, name) values ($1, $2, $3)")
        .bind(id)
        .bind(&user)
        .bind(format!("Synthetic {id}"))
        .execute(owner)
        .await
        .unwrap();
}

async fn open_chart(app: &PgPool, ws: &str) {
    let mut tx = TenantTx::begin(app, ws).await.unwrap();
    for (name, code, kind, currency) in [
        ("cash", "1000", AccountKind::Asset, "USD"),
        ("receivable", "1200", AccountKind::Asset, "USD"),
        ("bank-eur", "1010", AccountKind::Asset, "EUR"),
        ("wallet", "2000", AccountKind::Liability, "USD"),
        ("fees", "4000", AccountKind::Income, "USD"),
    ] {
        ledger::accounts::open(
            tx.conn(),
            &Account {
                id: acct(ws, name),
                workspace_id: WorkspaceId::new(ws.to_owned()).unwrap(),
                code: code.to_owned(),
                name: format!("{name} account"),
                kind,
                currency: Currency::parse(currency).unwrap(),
            },
        )
        .await
        .unwrap();
    }
    tx.commit().await.unwrap();
}

async fn env(server: &TempPostgres, rls: bool) -> Env {
    let db = server.fresh_database().await.unwrap();
    let owner = server.owner_pool(&db).await.unwrap();
    for ws in [A, B] {
        seed_workspace(&owner, ws).await;
    }
    if rls {
        sqlx::raw_sql(include_str!("../rls/parts/finance/ledger.sql"))
            .execute(&owner)
            .await
            .unwrap();
    }
    let app = PgPoolOptions::new()
        .max_connections(10)
        .connect(&server.app_url(&db))
        .await
        .unwrap();
    for ws in [A, B] {
        open_chart(&app, ws).await;
    }
    Env { owner, app }
}

async fn post_committed(pool: &PgPool, journal: &Journal) -> Result<Posted, PostError> {
    let mut tx = TenantTx::begin(pool, journal.workspace_id.as_str()).await?;
    let posted = ledger::post(tx.conn(), journal).await?;
    tx.commit().await?;
    Ok(posted)
}

async fn count(pool: &PgPool, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("select count(*) from {table}")))
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn counts(pool: &PgPool) -> [i64; 4] {
    [
        count(pool, "ledger_journal").await,
        count(pool, "ledger_line").await,
        count(pool, "outbox_event").await,
        count(pool, "ledger_provider_event").await,
    ]
}

fn sqlstate(error: &sqlx::Error) -> String {
    error
        .as_database_error()
        .and_then(|e| e.code().map(|c| c.to_string()))
        .unwrap_or_default()
}

fn db_state(error: &PostError) -> String {
    match error {
        PostError::Database(e) => sqlstate(e),
        other => format!("not a database error: {other:?}"),
    }
}

/// Writes an entry the way no application would: straight SQL, no Rust rules in the way.
async fn raw_entry(
    conn: &mut PgConnection,
    ws: &str,
    id: &str,
    seq: i64,
    lines: &[(&str, &str, i64, i64)],
) -> Result<(), sqlx::Error> {
    raw_entry_with(
        conn,
        ws,
        id,
        seq,
        (&format!("raw-key-{id}"), &"a".repeat(64)),
        lines,
    )
    .await
}

async fn raw_entry_with(
    conn: &mut PgConnection,
    ws: &str,
    id: &str,
    seq: i64,
    (key, hash): (&str, &str),
    lines: &[(&str, &str, i64, i64)],
) -> Result<(), sqlx::Error> {
    sqlx::query("insert into ledger_sequence (workspace_id) values ($1) on conflict do nothing")
        .bind(ws)
        .execute(&mut *conn)
        .await?;
    sqlx::query(
        "insert into ledger_journal (id, workspace_id, seq, ledger_date, source_type, source_id, actor,
                                     policy_version, idempotency_key, content_hash)
         values ($1, $2, $3, '2026-11-06', 'fee.payment', 'pay-1', 'user-bursar', 'fees.v1', $4, $5)",
    )
    .bind(id)
    .bind(ws)
    .bind(seq)
    .bind(key)
    .bind(hash)
    .execute(&mut *conn)
    .await?;
    for (no, (account, currency, debit, credit)) in lines.iter().enumerate() {
        sqlx::query(
            "insert into ledger_line (journal_id, line_no, workspace_id, account_id, currency, debit_minor, credit_minor)
             values ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(id)
        .bind(i32::try_from(no + 1).unwrap())
        .bind(ws)
        .bind(if account.contains(':') { (*account).to_owned() } else { format!("{ws}:{account}") })
        .bind(currency)
        .bind(debit)
        .bind(credit)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// Runs a raw entry in its own transaction and returns what the database said at commit.
async fn raw_commit(
    pool: &PgPool,
    id: &str,
    lines: &[(&str, &str, i64, i64)],
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    raw_entry(&mut tx, A, id, 50, lines).await?;
    tx.commit().await
}

async fn a_balanced_entry_is_posted_with_its_lines_its_number_and_one_outbox_row(
    server: &TempPostgres,
) {
    let env = env(server, false).await;
    let first = entry(A, "j-0001", "pay-1-attempt-1", 150_000);
    let second = entry(A, "j-0002", "pay-2-attempt-1", 25_000);
    let one = post_committed(&env.app, &first).await.unwrap();
    let two = post_committed(&env.app, &second).await.unwrap();
    assert_eq!(
        (one.journal_id.as_str(), one.seq, one.replayed),
        ("j-0001", 1, false)
    );
    assert_eq!((two.seq, two.replayed), (2, false));
    assert_eq!(counts(&env.owner).await, [2, 4, 2, 0]);

    let (topic, aggregate, payload): (String, String, serde_json::Value) = sqlx::query_as(
        "select topic, aggregate_id, payload from outbox_event where aggregate_id = 'j-0001'",
    )
    .fetch_one(&env.owner)
    .await
    .unwrap();
    assert_eq!(
        (topic.as_str(), aggregate.as_str()),
        ("ledger.posted", "j-0001")
    );
    assert_eq!(
        payload,
        json!({"journalId": "j-0001", "seq": 1, "ledgerDate": "2026-11-06",
               "sourceType": "fee.payment", "sourceId": "pay-1", "reversalOf": null})
    );

    let mut tx = TenantTx::begin(&env.app, A).await.unwrap();
    let stored = ledger::journal(tx.conn(), A, "j-0001")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        stored.journal, first,
        "what is read back is what was posted"
    );
    assert_eq!(stored.seq, 1);

    let books = ledger::balances(tx.conn(), A, None).await.unwrap();
    let folded = fold(first.lines.iter().chain(second.lines.iter())).unwrap();
    assert_eq!(
        books, folded,
        "the database's sums are the pure fold of the same lines"
    );
    assert_eq!(
        account_balance(AccountKind::Asset, books.get(&acct(A, "cash"), &usd())),
        175_000
    );
    assert!(
        ledger::trial_balance(tx.conn(), A, None)
            .await
            .unwrap()
            .is_balanced()
    );
    let accounts = ledger::accounts::list(tx.conn(), A).await.unwrap();
    assert_eq!(accounts.len(), 5);
    assert_eq!(accounts[0].code, "1000");
    let cash = ledger::accounts::find(tx.conn(), A, "1000")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(cash.id, acct(A, "cash"));
    assert!(
        ledger::accounts::find(tx.conn(), A, "9999")
            .await
            .unwrap()
            .is_none()
    );
}

async fn the_database_refuses_an_unbalanced_entry_whatever_wrote_it(server: &TempPostgres) {
    let env = env(server, false).await;
    for (what, pool) in [("owner", &env.owner), ("application role", &env.app)] {
        let skewed = raw_commit(
            pool,
            "raw-skew",
            &[("cash", "USD", 100, 0), ("fees", "USD", 0, 99)],
        )
        .await
        .unwrap_err();
        assert_eq!(sqlstate(&skewed), "23514", "{what}: {skewed}");
        assert!(skewed.to_string().contains("does not balance"), "{skewed}");

        let lonely = raw_commit(pool, "raw-one", &[("cash", "USD", 100, 0)])
            .await
            .unwrap_err();
        assert_eq!(sqlstate(&lonely), "23514", "{what}: {lonely}");

        let empty = raw_commit(pool, "raw-none", &[]).await.unwrap_err();
        assert_eq!(sqlstate(&empty), "23514", "{what}: {empty}");

        // Two currencies, each balanced only against the other: not a balanced entry.
        let crossed = raw_commit(
            pool,
            "raw-fx",
            &[("cash", "USD", 100, 0), ("bank-eur", "EUR", 0, 100)],
        )
        .await
        .unwrap_err();
        assert_eq!(sqlstate(&crossed), "23514", "{what}: {crossed}");
    }
    assert_eq!(
        counts(&env.owner).await,
        [0, 0, 0, 0],
        "none of them left a trace"
    );

    // The check waits for COMMIT: the same entry is fine once its second line has arrived.
    let mut tx = env.app.begin().await.unwrap();
    raw_entry(&mut tx, A, "raw-late", 1, &[("cash", "USD", 100, 0)])
        .await
        .unwrap();
    sqlx::query(
        "insert into ledger_line (journal_id, line_no, workspace_id, account_id, currency, credit_minor)
         values ('raw-late', 2, $1, $2, 'USD', 100)",
    )
    .bind(A)
    .bind(format!("{A}:fees"))
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(counts(&env.owner).await, [1, 2, 0, 0]);
}

async fn the_database_refuses_lines_that_break_a_column_rule(server: &TempPostgres) {
    let env = env(server, false).await;
    let a_fees = format!("{A}:fees");
    let b_fees = format!("{B}:fees");
    let cases: Vec<(&str, &str, Vec<RawLine<'_>>, &str)> = vec![
        ("zero", A, vec![("cash", "USD", 0, 0)], "23514"),
        ("negative", A, vec![("cash", "USD", -100, 0)], "23514"),
        ("both sides", A, vec![("cash", "USD", 100, 100)], "23514"),
        (
            "above the safe amount",
            A,
            vec![("cash", "USD", 9_007_199_254_740_992, 0)],
            "23514",
        ),
        (
            "a currency that is not a code",
            A,
            vec![("cash", "usd", 100, 0)],
            "23514",
        ),
        (
            "a currency other than the account's",
            A,
            vec![("cash", "EUR", 100, 0)],
            "23503",
        ),
        (
            "an account that does not exist",
            A,
            vec![("nowhere", "USD", 100, 0)],
            "23503",
        ),
        (
            "another workspace's account",
            B,
            vec![(a_fees.as_str(), "USD", 100, 0)],
            "23503",
        ),
        (
            "the right workspace's account",
            B,
            vec![(b_fees.as_str(), "USD", 0, 100), ("cash", "USD", 100, 0)],
            "",
        ),
    ];
    for (what, ws, lines, expected) in cases {
        let mut tx = env.owner.begin().await.unwrap();
        let outcome = raw_entry(&mut tx, ws, "raw-x", 1, &lines).await;
        if expected.is_empty() {
            outcome.expect(what);
            tx.commit().await.expect("a well-formed entry commits");
        } else {
            let error = outcome.expect_err(what);
            assert_eq!(sqlstate(&error), expected, "{what}: {error}");
        }
    }
    assert_eq!(
        counts(&env.owner).await,
        [1, 2, 0, 0],
        "only the well-formed entry is there"
    );
}

async fn posted_rows_cannot_be_updated_deleted_truncated_or_added_to(server: &TempPostgres) {
    let env = env(server, false).await;
    let posted = entry(A, "j-0001", "pay-1-attempt-1", 100);
    post_committed(&env.app, &posted).await.unwrap();
    sqlx::query("insert into ledger_provider_event (workspace_id, provider, external_id, reference, provider_status, content_hash, journal_id) values ($1, 'stripe', 'evt_1', 'o1', 'captured', repeat('b', 64), 'j-0001')")
        .bind(A)
        .execute(&env.owner)
        .await
        .unwrap();

    let attacks = [
        "update ledger_journal set memo = 'edited'",
        "update ledger_journal set seq = seq",
        "delete from ledger_journal",
        "update ledger_line set debit_minor = 1 where debit_minor > 0",
        "update ledger_line set memo = 'edited'",
        "delete from ledger_line",
        "update ledger_provider_event set provider_status = 'failed'",
        "delete from ledger_provider_event",
        "update ledger_account set kind = 'expense'",
        "update ledger_account set currency = 'EUR'",
        "update ledger_account set code = '1'",
    ];
    for pool in [&env.owner, &env.app] {
        for sql in attacks {
            let error = sqlx::query(sql).execute(pool).await.unwrap_err();
            assert_eq!(sqlstate(&error), "23001", "{sql}: {error}");
        }
    }
    for table in ["ledger_journal", "ledger_line", "ledger_provider_event"] {
        let truncate = sqlx::query(sqlx::AssertSqlSafe(format!("truncate {table} cascade")))
            .execute(&env.owner)
            .await
            .unwrap_err();
        assert_eq!(sqlstate(&truncate), "23001", "{table}: {truncate}");
    }
    assert_eq!(counts(&env.owner).await, [1, 2, 1, 1], "nothing moved");

    // An account may be renamed; nothing about what it is can change.
    sqlx::query("update ledger_account set name = 'Cash and bank' where code = '1000'")
        .execute(&env.app)
        .await
        .unwrap();

    // A later transaction cannot add a balanced pair to an old entry either.
    let mut tx = env.owner.begin().await.unwrap();
    let add = sqlx::query(
        "insert into ledger_line (journal_id, line_no, workspace_id, account_id, currency, debit_minor)
         values ('j-0001', 3, $1, $2, 'USD', 5)",
    )
    .bind(A)
    .bind(format!("{A}:cash"))
    .execute(&mut *tx)
    .await
    .unwrap_err();
    assert_eq!(sqlstate(&add), "23001", "{add}");
    drop(tx);

    // Tampering with the owner's powers is possible; it is also detected the next time the entry is read.
    sqlx::query("alter table ledger_line disable trigger ledger_line_immutable")
        .execute(&env.owner)
        .await
        .unwrap();
    sqlx::query("update ledger_line set memo = 'quietly edited' where line_no = 1")
        .execute(&env.owner)
        .await
        .unwrap();
    let mut tx = TenantTx::begin(&env.app, A).await.unwrap();
    let read = ledger::journal(tx.conn(), A, "j-0001").await.unwrap_err();
    assert!(matches!(read, PostError::Corrupt { .. }), "{read:?}");
}

async fn a_retry_replays_the_first_result_and_burns_no_number(server: &TempPostgres) {
    let env = env(server, false).await;
    let first = post_committed(&env.app, &entry(A, "j-0001", "pay-1-attempt-1", 100))
        .await
        .unwrap();
    let before = counts(&env.owner).await;

    // The retry chooses another entry id; the key and the content are what identify it.
    let again = post_committed(&env.app, &entry(A, "j-0099", "pay-1-attempt-1", 100))
        .await
        .unwrap();
    assert_eq!(
        again,
        Posted {
            journal_id: "j-0001".into(),
            seq: 1,
            replayed: true
        }
    );
    assert_eq!(first.journal_id, again.journal_id);
    assert_eq!(
        counts(&env.owner).await,
        before,
        "a replay writes nothing, outbox included"
    );

    let next = post_committed(&env.app, &entry(A, "j-0002", "pay-2-attempt-1", 100))
        .await
        .unwrap();
    assert_eq!(next.seq, 2, "the replay did not use up number 2");
    let last: i64 =
        sqlx::query_scalar("select last_seq from ledger_sequence where workspace_id = $1")
            .bind(A)
            .fetch_one(&env.owner)
            .await
            .unwrap();
    assert_eq!(last, 2);
}

async fn the_same_key_with_different_content_is_refused(server: &TempPostgres) {
    let env = env(server, false).await;
    post_committed(&env.app, &entry(A, "j-0001", "pay-1-attempt-1", 100))
        .await
        .unwrap();
    let before = counts(&env.owner).await;

    let mut other_actor = draft(A, "j-0002", "pay-1-attempt-1", 100);
    other_actor.actor = "someone-else".into();
    for (what, journal) in [
        ("another amount", entry(A, "j-0002", "pay-1-attempt-1", 101)),
        ("another actor", other_actor.validate().unwrap()),
    ] {
        let refused = post_committed(&env.app, &journal).await.unwrap_err();
        assert!(
            matches!(&refused, PostError::KeyReused { journal_id } if journal_id == "j-0001"),
            "{what}: {refused:?}"
        );
        assert_eq!(refused.conflict_code(), Some("idempotency-key-reused"));
    }
    assert_eq!(counts(&env.owner).await, before);

    // Keys belong to a workspace: B may use the same text for its own entry.
    let b = post_committed(&env.app, &entry(B, "j-b-0001", "pay-1-attempt-1", 100))
        .await
        .unwrap();
    assert_eq!(
        (b.seq, b.replayed),
        (1, false),
        "each workspace counts its own postings"
    );
}

async fn concurrent_posts_with_one_key_leave_exactly_one_entry(server: &TempPostgres) {
    let env = env(server, false).await;
    sqlx::raw_sql(
        "create function slow_line() returns trigger language plpgsql as $$
         begin perform pg_sleep(0.25); return new; end $$;
         create trigger slow_line before insert on ledger_line
             for each row execute function slow_line();",
    )
    .execute(&env.owner)
    .await
    .unwrap();

    let mut handles = Vec::new();
    for n in 0..6 {
        let pool = env.app.clone();
        handles.push(tokio::spawn(async move {
            let journal = entry(A, &format!("j-race-{n}"), "pay-race-attempt-1", 4_200);
            post_committed(&pool, &journal).await
        }));
    }
    let mut results = Vec::new();
    for handle in handles {
        results.push(handle.await.unwrap().unwrap());
    }
    let fresh = results.iter().filter(|p| !p.replayed).count();
    let ids: BTreeSet<&str> = results.iter().map(|p| p.journal_id.as_str()).collect();
    assert_eq!(
        (fresh, ids.len()),
        (1, 1),
        "one writer, five replays of its result: {results:?}"
    );
    assert!(results.iter().all(|p| p.seq == 1));
    assert_eq!(counts(&env.owner).await, [1, 2, 1, 0]);

    // The workspace's counter now exists, so a second race meets the lock rather than the counter's
    // creation: the five that lose must not use up posting numbers on their way to replaying.
    let mut handles = Vec::new();
    for n in 0..6 {
        let pool = env.app.clone();
        handles.push(tokio::spawn(async move {
            let journal = entry(A, &format!("j-again-{n}"), "pay-race-attempt-2", 4_300);
            post_committed(&pool, &journal).await
        }));
    }
    let mut again = Vec::new();
    for handle in handles {
        again.push(handle.await.unwrap().unwrap());
    }
    assert_eq!(again.iter().filter(|p| !p.replayed).count(), 1, "{again:?}");
    assert!(again.iter().all(|p| p.seq == 2), "{again:?}");
    let last: i64 =
        sqlx::query_scalar("select last_seq from ledger_sequence where workspace_id = $1")
            .bind(A)
            .fetch_one(&env.owner)
            .await
            .unwrap();
    assert_eq!(last, 2, "five replays used no numbers");

    // Different keys race for numbers: all are posted, numbered once each, in some order.
    let mut handles = Vec::new();
    for n in 0..6 {
        let pool = env.app.clone();
        handles.push(tokio::spawn(async move {
            let journal = entry(
                A,
                &format!("j-many-{n}"),
                &format!("pay-many-attempt-{n}"),
                100 + n,
            );
            post_committed(&pool, &journal).await
        }));
    }
    let mut seqs = BTreeSet::new();
    for handle in handles {
        seqs.insert(handle.await.unwrap().unwrap().seq);
    }
    assert_eq!(
        seqs,
        (3..=8).collect::<BTreeSet<i64>>(),
        "numbers are gap-free"
    );
    assert_eq!(counts(&env.owner).await, [8, 16, 8, 0]);
    let mut tx = TenantTx::begin(&env.app, A).await.unwrap();
    assert!(
        ledger::trial_balance(tx.conn(), A, None)
            .await
            .unwrap()
            .is_balanced()
    );
}

async fn a_writer_that_skips_the_lock_still_cannot_double_post(server: &TempPostgres) {
    let env = env(server, false).await;
    sqlx::query("insert into ledger_sequence (workspace_id) values ($1)")
        .bind(A)
        .execute(&env.owner)
        .await
        .unwrap();
    // A writer that ignores the ledger lock holds the key in a transaction that has not committed.
    let attempt = entry(A, "j-0001", "pay-1-attempt-1", 100);
    let mut rogue = env.owner.begin().await.unwrap();
    raw_entry_with(
        &mut rogue,
        A,
        "j-rogue",
        5,
        (&attempt.idempotency_key, &attempt.content_hash()),
        &[("cash", "USD", 100, 0), ("fees", "USD", 0, 100)],
    )
    .await
    .unwrap();

    // post() takes the lock, finds nothing committed, and waits at the unique index for the rogue.
    let pool = env.app.clone();
    let waiting = tokio::spawn(async move { post_committed(&pool, &attempt).await });
    tokio::time::sleep(std::time::Duration::from_millis(400)).await;
    assert!(
        !waiting.is_finished(),
        "post() waits for the other writer instead of failing"
    );
    rogue.commit().await.unwrap();

    let replay = waiting.await.unwrap().unwrap();
    assert_eq!(
        (replay.journal_id.as_str(), replay.replayed),
        ("j-rogue", true)
    );
    assert_eq!(count(&env.owner, "ledger_journal").await, 1);
    assert_eq!(
        count(&env.owner, "outbox_event").await,
        0,
        "the loser announced nothing"
    );
}

async fn a_rolled_back_transaction_leaves_nothing_and_a_forced_failure_rolls_back_everything(
    server: &TempPostgres,
) {
    let env = env(server, false).await;
    let mut tx = TenantTx::begin(&env.app, A).await.unwrap();
    ledger::post(tx.conn(), &entry(A, "j-0001", "pay-1-attempt-1", 100))
        .await
        .unwrap();
    drop(tx);
    assert_eq!(
        counts(&env.owner).await,
        [0, 0, 0, 0],
        "dropping the transaction rolls it back"
    );
    assert_eq!(
        count(&env.owner, "ledger_sequence").await,
        0,
        "and the number is not burnt"
    );

    // The outbox refuses its insert, the last step of posting: the entry and its lines vanish too.
    sqlx::raw_sql(
        "create function outbox_is_down() returns trigger language plpgsql as $$
         begin raise exception 'outbox is down'; end $$;
         create trigger outbox_is_down before insert on outbox_event
             for each row execute function outbox_is_down();",
    )
    .execute(&env.owner)
    .await
    .unwrap();
    let failed = post_committed(&env.app, &entry(A, "j-0001", "pay-1-attempt-1", 100))
        .await
        .unwrap_err();
    assert!(failed.to_string().contains("outbox is down"), "{failed}");
    assert_eq!(counts(&env.owner).await, [0, 0, 0, 0]);
    assert_eq!(count(&env.owner, "ledger_sequence").await, 0);

    sqlx::raw_sql("drop trigger outbox_is_down on outbox_event")
        .execute(&env.owner)
        .await
        .unwrap();
    let ok = post_committed(&env.app, &entry(A, "j-0001", "pay-1-attempt-1", 100))
        .await
        .unwrap();
    assert_eq!(
        (ok.seq, ok.replayed),
        (1, false),
        "the same attempt posts once the outbox is back"
    );

    // A failure after posting, in the caller's own step, takes the posting with it.
    let mut tx = TenantTx::begin(&env.app, A).await.unwrap();
    ledger::post(tx.conn(), &entry(A, "j-0002", "pay-2-attempt-1", 100))
        .await
        .unwrap();
    let bad = sqlx::query("insert into ledger_account (id, workspace_id, code, name, kind, currency) values ('dup', $1, '1000', 'Duplicate code', 'asset', 'USD')")
        .bind(A)
        .execute(tx.conn())
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&bad), "23505");
    drop(tx);
    assert_eq!(counts(&env.owner).await, [1, 2, 1, 0]);
}

async fn a_reversal_is_a_new_entry_and_happens_once(server: &TempPostgres) {
    let env = env(server, false).await;
    let original = entry(A, "j-0001", "pay-1-attempt-1", 150_000);
    post_committed(&env.app, &original).await.unwrap();

    let mut tx = TenantTx::begin(&env.app, A).await.unwrap();
    let stored = ledger::journal(tx.conn(), A, "j-0001")
        .await
        .unwrap()
        .unwrap();
    assert!(
        ledger::reversed_by(tx.conn(), A, "j-0001")
            .await
            .unwrap()
            .is_none()
    );
    let undo = reverse(&stored.journal, undo_of("j-0002", "pay-1-void-1")).unwrap();
    let posted = ledger::post(tx.conn(), &undo).await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!(posted.seq, 2);
    assert_eq!(
        count(&env.owner, "ledger_journal").await,
        2,
        "the original is still there"
    );

    let mut tx = TenantTx::begin(&env.app, A).await.unwrap();
    let by = ledger::reversed_by(tx.conn(), A, "j-0001").await.unwrap();
    assert_eq!(by.as_deref(), Some("j-0002"));
    let now = ledger::balances(tx.conn(), A, None).await.unwrap();
    assert!(
        now.iter().all(|(_, _, t)| t.net_debit() == 0),
        "the books are back to zero"
    );
    let before = ledger::balances(tx.conn(), A, Some("2026-11-06"))
        .await
        .unwrap();
    assert_eq!(
        before.get(&acct(A, "cash"), &usd()).debit,
        150_000,
        "as of the day before the correction"
    );
    let after = ledger::trial_balance(tx.conn(), A, Some("2026-11-07"))
        .await
        .unwrap();
    assert!(
        after
            .rows()
            .iter()
            .all(|r| r.debit_balance == 0 && r.credit_balance == 0)
    );
    let bad_day = ledger::balances(tx.conn(), A, Some("2026-02-30")).await;
    assert!(matches!(bad_day, Err(PostError::Rule(_))), "{bad_day:?}");
    drop(tx);

    // A second correction of the same entry is refused by the database, whatever key it carries.
    let second = reverse(&original, undo_of("j-0003", "pay-1-void-2")).unwrap();
    let refused = post_committed(&env.app, &second).await.unwrap_err();
    assert_eq!(db_state(&refused), "23505", "{refused:?}");

    // A "reversal" that does not mirror the entry it names fails at commit, though Rust accepts it:
    // only the database sees both entries.
    post_committed(&env.app, &entry(A, "j-0004", "pay-4-attempt-1", 70))
        .await
        .unwrap();
    let mut fake = draft(A, "j-fake", "fake-attempt-1", 71);
    fake.reversal_of = Some(JournalId::parse("j-0004").unwrap());
    let mut tx = TenantTx::begin(&env.app, A).await.unwrap();
    ledger::post(tx.conn(), &fake.validate().unwrap())
        .await
        .unwrap();
    let commit = tx.commit().await.unwrap_err();
    assert_eq!(sqlstate(&commit), "23514", "{commit}");
    assert!(commit.to_string().contains("does not mirror"), "{commit}");

    // So does a reversal of a reversal.
    let mut chain = draft(A, "j-chain", "chain-attempt-1", 100);
    chain.reversal_of = Some(JournalId::parse("j-0002").unwrap());
    let mut tx = TenantTx::begin(&env.app, A).await.unwrap();
    ledger::post(tx.conn(), &chain.validate().unwrap())
        .await
        .unwrap();
    let commit = tx.commit().await.unwrap_err();
    assert_eq!(sqlstate(&commit), "23514", "{commit}");
    assert!(
        commit.to_string().contains("reverses a reversal"),
        "{commit}"
    );
    assert_eq!(
        count(&env.owner, "ledger_journal").await,
        3,
        "neither bad entry was kept"
    );
}

async fn another_workspace_cannot_read_or_write_through_the_application(server: &TempPostgres) {
    let env = env(server, false).await;
    post_committed(&env.app, &entry(A, "j-0001", "pay-1-attempt-1", 100))
        .await
        .unwrap();

    // B asking for A's entry by id: it is not B's, so it is simply not there.
    let mut tx = TenantTx::begin(&env.app, B).await.unwrap();
    assert!(
        ledger::journal(tx.conn(), B, "j-0001")
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        ledger::reversed_by(tx.conn(), B, "j-0001")
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(
        ledger::balances(tx.conn(), B, None)
            .await
            .unwrap()
            .iter()
            .count(),
        0
    );
    assert_eq!(ledger::accounts::list(tx.conn(), B).await.unwrap().len(), 5);
    assert!(
        ledger::accounts::find(tx.conn(), B, "1000")
            .await
            .unwrap()
            .is_some()
    );
    // Naming A's workspace from B's transaction is a bug in the caller, and every function says so.
    for attempt in [
        ledger::journal(tx.conn(), A, "j-0001").await.map(|_| ()),
        ledger::reversed_by(tx.conn(), A, "j-0001")
            .await
            .map(|_| ()),
        ledger::balances(tx.conn(), A, None).await.map(|_| ()),
        ledger::trial_balance(tx.conn(), A, None).await.map(|_| ()),
        ledger::accounts::list(tx.conn(), A).await.map(|_| ()),
        ledger::accounts::find(tx.conn(), A, "1000")
            .await
            .map(|_| ()),
    ] {
        assert!(
            matches!(attempt, Err(PostError::WrongWorkspace)),
            "{attempt:?}"
        );
    }
    drop(tx);

    // An entry for A cannot be posted from B's transaction, nor from one bound to nobody.
    let mut tx = TenantTx::begin(&env.app, B).await.unwrap();
    let wrong = ledger::post(tx.conn(), &entry(A, "j-0002", "pay-2-attempt-1", 5))
        .await
        .unwrap_err();
    assert!(matches!(wrong, PostError::WrongWorkspace), "{wrong:?}");
    drop(tx);
    let mut bare = env.app.begin().await.unwrap();
    let unbound = ledger::post(&mut bare, &entry(A, "j-0002", "pay-2-attempt-1", 5))
        .await
        .unwrap_err();
    assert!(matches!(unbound, PostError::WrongWorkspace), "{unbound:?}");
    drop(bare);

    // B's entry that names A's account is refused by the composite foreign key, not by luck.
    let mut sneaky = draft(B, "j-b-0001", "sneak-attempt-1", 100);
    sneaky.lines[0] = Line::debit(acct(A, "cash"), money(100));
    let refused = post_committed(&env.app, &sneaky.validate().unwrap())
        .await
        .unwrap_err();
    assert_eq!(db_state(&refused), "23503", "{refused:?}");
    assert_eq!(
        counts(&env.owner).await,
        [1, 2, 1, 0],
        "A's entry only; nothing leaked either way"
    );
}

async fn row_level_security_backs_the_application_up(server: &TempPostgres) {
    let env = env(server, true).await;
    post_committed(&env.app, &entry(A, "j-0001", "pay-1-attempt-1", 100))
        .await
        .unwrap();
    post_committed(&env.app, &entry(B, "j-b-0001", "pay-1-attempt-1", 200))
        .await
        .unwrap();
    sqlx::query("insert into ledger_provider_event (workspace_id, provider, external_id, reference, provider_status, content_hash, journal_id) values ($1, 'stripe', 'evt_1', 'o1', 'captured', repeat('b', 64), 'j-0001')")
        .bind(A)
        .execute(&env.owner)
        .await
        .unwrap();

    for table in [
        "ledger_account",
        "ledger_sequence",
        "ledger_journal",
        "ledger_line",
        "ledger_provider_event",
    ] {
        let unbound: i64 = count(&env.app, table).await;
        assert_eq!(unbound, 0, "{table}: no workspace bound, nothing visible");
        let mut tx = TenantTx::begin(&env.app, A).await.unwrap();
        let seen: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "select distinct workspace_id from {table}"
        )))
        .fetch_all(tx.conn())
        .await
        .unwrap();
        assert_eq!(seen, [A], "{table}: only the bound workspace");
    }

    let mut tx = TenantTx::begin(&env.app, A).await.unwrap();
    let planted = sqlx::query(
        "insert into ledger_journal (id, workspace_id, seq, ledger_date, source_type, source_id, actor, policy_version, idempotency_key, content_hash)
         values ('j-plant', $1, 99, '2026-11-06', 'raw', 'r', 'x', 'v', 'plant-key-1', repeat('a', 64))",
    )
    .bind(B)
    .execute(tx.conn())
    .await
    .unwrap_err();
    assert_eq!(
        sqlstate(&planted),
        "42501",
        "WITH CHECK refuses a row for another workspace: {planted}"
    );
    drop(tx);

    // The application's own steps all work with the policies on, including the trigger's reads.
    let again = post_committed(&env.app, &entry(A, "j-0002", "pay-2-attempt-1", 5))
        .await
        .unwrap();
    assert_eq!(again.seq, 2);
    let mut tx = TenantTx::begin(&env.app, B).await.unwrap();
    let theirs: i64 = sqlx::query_scalar("select count(*) from ledger_journal where id = 'j-0001'")
        .fetch_one(tx.conn())
        .await
        .unwrap();
    assert_eq!(
        theirs, 0,
        "the policy hides A's entry even from a query that names it"
    );
    assert_eq!(
        ledger::balances(tx.conn(), B, None)
            .await
            .unwrap()
            .get(&acct(B, "cash"), &usd())
            .debit,
        200
    );
}

fn provider_event(
    external_id: &str,
    status: &str,
    amount: i64,
) -> domain_finance::ledger::ProviderEvent {
    ProviderEventDraft {
        provider: "stripe".into(),
        external_id: external_id.into(),
        reference: "order_77".into(),
        status: status.into(),
        evidence: json!({"amount": amount, "currency": "USD"}),
    }
    .validate()
    .unwrap()
}

async fn post_event(
    pool: &PgPool,
    event: &domain_finance::ledger::ProviderEvent,
    journal: &Journal,
) -> Result<Posted, PostError> {
    let mut tx = TenantTx::begin(pool, journal.workspace_id.as_str()).await?;
    let posted = ledger::post_provider_event(tx.conn(), event, journal).await?;
    tx.commit().await?;
    Ok(posted)
}

async fn a_provider_event_is_accounted_for_once(server: &TempPostgres) {
    let env = env(server, false).await;
    let event = provider_event("evt_1", "captured", 5_000);
    let first = post_event(
        &env.app,
        &event,
        &entry(A, "j-0001", "webhook-evt_1-a", 5_000),
    )
    .await
    .unwrap();
    assert_eq!((first.seq, first.replayed), (1, false));
    assert_eq!(counts(&env.owner).await, [1, 2, 1, 1]);

    // The provider delivers it again; the worker computed another entry id, another key, even another amount.
    let again = post_event(
        &env.app,
        &event,
        &entry(A, "j-0002", "webhook-evt_1-b", 5_001),
    )
    .await
    .unwrap();
    assert_eq!(
        again,
        Posted {
            journal_id: "j-0001".into(),
            seq: 1,
            replayed: true
        }
    );
    assert_eq!(
        counts(&env.owner).await,
        [1, 2, 1, 1],
        "a replayed webhook posts nothing"
    );

    // The same id with different facts is not a replay: refused, and nothing is written.
    let altered = post_event(
        &env.app,
        &provider_event("evt_1", "refunded", 5_000),
        &entry(A, "j-0003", "webhook-evt_1-c", 5_000),
    )
    .await
    .unwrap_err();
    assert_eq!(
        altered.conflict_code(),
        Some("provider-event-changed"),
        "{altered:?}"
    );
    assert_eq!(counts(&env.owner).await, [1, 2, 1, 1]);

    // Another event posts on its own; the same event id in another workspace is another event.
    let second = post_event(
        &env.app,
        &provider_event("evt_2", "captured", 700),
        &entry(A, "j-0004", "webhook-evt_2-a", 700),
    )
    .await
    .unwrap();
    assert_eq!(second.seq, 2);
    let other = post_event(
        &env.app,
        &event,
        &entry(B, "j-b-0001", "webhook-evt_1-a", 5_000),
    )
    .await
    .unwrap();
    assert_eq!((other.seq, other.replayed), (1, false));

    let (reference, status): (String, String) = sqlx::query_as(
        "select reference, provider_status from ledger_provider_event where workspace_id = $1 and external_id = 'evt_1'",
    )
    .bind(A)
    .fetch_one(&env.owner)
    .await
    .unwrap();
    assert_eq!(
        (reference.as_str(), status.as_str()),
        ("order_77", "captured")
    );

    // The unique key is the last defence even if the lock were skipped.
    let dup = sqlx::query("insert into ledger_provider_event (workspace_id, provider, external_id, reference, provider_status, content_hash, journal_id) values ($1, 'stripe', 'evt_1', 'o', 's', repeat('c', 64), 'j-0004')")
        .bind(A)
        .execute(&env.owner)
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&dup), "23505");
}

async fn concurrent_webhook_deliveries_post_once(server: &TempPostgres) {
    let env = env(server, false).await;
    sqlx::raw_sql(
        "create function slow_line() returns trigger language plpgsql as $$
         begin perform pg_sleep(0.2); return new; end $$;
         create trigger slow_line before insert on ledger_line
             for each row execute function slow_line();",
    )
    .execute(&env.owner)
    .await
    .unwrap();
    let mut handles = Vec::new();
    for n in 0..6 {
        let pool = env.app.clone();
        handles.push(tokio::spawn(async move {
            let event = provider_event("evt_race", "captured", 9_000);
            let journal = entry(
                A,
                &format!("j-hook-{n}"),
                &format!("webhook-attempt-{n}"),
                9_000,
            );
            post_event(&pool, &event, &journal).await
        }));
    }
    let mut results = Vec::new();
    for handle in handles {
        results.push(handle.await.unwrap().unwrap());
    }
    let ids: BTreeSet<&str> = results.iter().map(|p| p.journal_id.as_str()).collect();
    assert_eq!(
        results.iter().filter(|p| !p.replayed).count(),
        1,
        "{results:?}"
    );
    assert_eq!(ids.len(), 1);
    assert_eq!(
        counts(&env.owner).await,
        [1, 2, 1, 1],
        "one entry, one event, one announcement"
    );
}

async fn a_journal_of_the_most_lines_posts_and_one_more_is_refused_by_the_database(
    server: &TempPostgres,
) {
    let env = env(server, false).await;
    let mut big = draft(A, "j-0001", "pay-big-attempt-1", 1);
    big.lines = (0..100)
        .flat_map(|_| {
            [
                Line::debit(acct(A, "cash"), money(7)),
                Line::credit(acct(A, "fees"), money(7)),
            ]
        })
        .collect();
    let posted = post_committed(&env.app, &big.validate().unwrap())
        .await
        .unwrap();
    assert_eq!(posted.seq, 1);
    assert_eq!(count(&env.owner, "ledger_line").await, 200);

    let mut tx = env.owner.begin().await.unwrap();
    let lines: Vec<(&str, &str, i64, i64)> = (0..101)
        .flat_map(|_| [("cash", "USD", 1, 0), ("fees", "USD", 0, 1)])
        .take(202)
        .collect();
    let error = raw_entry(&mut tx, A, "j-201", 9, &lines).await.unwrap_err();
    assert_eq!(
        sqlstate(&error),
        "23514",
        "line 201 is refused by its CHECK: {error}"
    );
}

async fn what_is_read_after_the_lock_is_current_and_the_lock_is_the_workspaces_own(
    server: &TempPostgres,
) {
    let env = env(server, false).await;
    let mut first = TenantTx::begin(&env.app, A).await.unwrap();
    ledger::lock_for_posting(first.conn(), A).await.unwrap();
    ledger::post(first.conn(), &entry(A, "j-lock-1", "lock-attempt-1", 700))
        .await
        .unwrap();

    // A second request that must read the books before it decides waits for the first to finish,
    // and then sees what the first posted.
    let pool = env.app.clone();
    let second = tokio::spawn(async move {
        let mut tx = TenantTx::begin(&pool, A).await.unwrap();
        ledger::lock_for_posting(tx.conn(), A).await.unwrap();
        let seen: i64 =
            sqlx::query_scalar("select count(*) from ledger_journal where workspace_id = $1")
                .bind(A)
                .fetch_one(&mut *tx.conn())
                .await
                .unwrap();
        tx.commit().await.unwrap();
        seen
    });
    tokio::time::sleep(std::time::Duration::from_millis(400)).await;
    assert!(
        !second.is_finished(),
        "the second request waits while the first holds the lock"
    );

    // Another workspace's lock is another lock: it does not wait.
    let mut other = TenantTx::begin(&env.app, B).await.unwrap();
    ledger::lock_for_posting(other.conn(), B).await.unwrap();
    other.commit().await.unwrap();

    first.commit().await.unwrap();
    assert_eq!(
        second.await.unwrap(),
        1,
        "it read after the first committed"
    );

    // The lock is only taken for the workspace the transaction is bound to.
    let mut tx = TenantTx::begin(&env.app, A).await.unwrap();
    let refused = ledger::lock_for_posting(tx.conn(), B).await.unwrap_err();
    assert!(matches!(refused, PostError::WrongWorkspace), "{refused:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_ledger() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    a_balanced_entry_is_posted_with_its_lines_its_number_and_one_outbox_row(&server).await;
    the_database_refuses_an_unbalanced_entry_whatever_wrote_it(&server).await;
    the_database_refuses_lines_that_break_a_column_rule(&server).await;
    posted_rows_cannot_be_updated_deleted_truncated_or_added_to(&server).await;
    a_retry_replays_the_first_result_and_burns_no_number(&server).await;
    the_same_key_with_different_content_is_refused(&server).await;
    concurrent_posts_with_one_key_leave_exactly_one_entry(&server).await;
    what_is_read_after_the_lock_is_current_and_the_lock_is_the_workspaces_own(&server).await;
    a_writer_that_skips_the_lock_still_cannot_double_post(&server).await;
    a_rolled_back_transaction_leaves_nothing_and_a_forced_failure_rolls_back_everything(&server)
        .await;
    a_reversal_is_a_new_entry_and_happens_once(&server).await;
    another_workspace_cannot_read_or_write_through_the_application(&server).await;
    row_level_security_backs_the_application_up(&server).await;
    a_provider_event_is_accounted_for_once(&server).await;
    concurrent_webhook_deliveries_post_once(&server).await;
    a_journal_of_the_most_lines_posts_and_one_more_is_refused_by_the_database(&server).await;
}
