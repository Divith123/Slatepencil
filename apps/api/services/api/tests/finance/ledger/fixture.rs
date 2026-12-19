//! Two institutions with the people who work in them, and helpers that read the books.

use std::collections::BTreeMap;

use persistence::testing::TempPostgres;
use serde_json::{Value, json};

use crate::finance_kit::{A, Fx, fixture as kit, learner, support::World};

pub(crate) const NILA: &str = "00000000-0000-4000-8000-0000000000a1";
pub(crate) const OMAR: &str = "00000000-0000-4000-8000-0000000000a2";

const RLS: [&str; 7] = [
    include_str!("../../../../../crates/persistence/rls/parts/finance/fees.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/finance/scholarships.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/finance/payroll.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/people/staff.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/campus/canteen.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/finance/accounting.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/finance/ledger.sql"),
];

/// The finance kit's people, three more administrators (so payroll can have its four different
/// people), a till, and two people on the payroll.
pub(crate) struct Ledgerfx {
    pub(crate) kit: Fx,
    pub(crate) admin: String,
    pub(crate) b: String,
    pub(crate) c: String,
    pub(crate) d: String,
    pub(crate) till: String,
    /// The connection URL of the application role, for the command-line tools.
    pub(crate) url: String,
}

impl std::ops::Deref for Ledgerfx {
    type Target = Fx;
    fn deref(&self) -> &Fx {
        &self.kit
    }
}

pub(crate) async fn fixture(server: &TempPostgres) -> Ledgerfx {
    let kit = kit(server, &RLS).await;
    let w = &kit.world;
    let (_, admin) = w.staff_member(A, "admin", "admin").await;
    let (_, b) = w.staff_member(A, "b", "admin").await;
    let (_, c) = w.staff_member(A, "c", "admin").await;
    let (_, d) = w.staff_member(A, "d", "admin").await;
    let (_, till) = w.staff_member(A, "till", "canteen").await;
    sqlx::query("update workspace set working_week = '[\"mon\",\"tue\",\"wed\",\"thu\",\"fri\"]'::jsonb where id = $1")
        .bind(A)
        .execute(&w.owner)
        .await
        .unwrap();
    for (id, first, last) in [(NILA, "Nila", "Menon"), (OMAR, "Omar", "Khan")] {
        sqlx::query("insert into staff_member (id, workspace_id, first_name, last_name, email) values ($1, $2, $3, $4, '')")
            .bind(id)
            .bind(A)
            .bind(first)
            .bind(last)
            .execute(&w.owner)
            .await
            .unwrap();
    }
    install_write_probe(&kit.world).await;
    let name: String = sqlx::query_scalar("select current_database()")
        .fetch_one(&kit.world.owner)
        .await
        .unwrap();
    let url = server.app_url(&name);
    Ledgerfx {
        kit,
        admin,
        b,
        c,
        d,
        till,
        url,
    }
}

/// Records, for every write a request makes to any table, the order it happened in and whether it
/// was the ledger's. A trigger per table keeps the record in the writer's own transaction, so the
/// order within one transaction is exact.
async fn install_write_probe(world: &World) {
    sqlx::raw_sql(
        "create table write_probe (
             n bigserial primary key, tx xid8 not null default pg_current_xact_id(),
             tbl text not null, ledger boolean not null);
         create function write_probe_note() returns trigger language plpgsql security definer as $$
           begin
             insert into write_probe (tbl, ledger) values (tg_table_name, left(tg_table_name, 7) = 'ledger_');
             return null;
           end $$;
         create function write_probe_outbox() returns trigger language plpgsql security definer as $$
           begin
             insert into write_probe (tbl, ledger) values (tg_table_name, new.topic = 'ledger.posted');
             return null;
           end $$;
         create trigger write_probe after insert on outbox_event
           for each row execute function write_probe_outbox();
         do $$ declare t text; begin
           for t in select tablename from pg_tables
                     where schemaname = 'public' and tablename not in ('write_probe', 'outbox_event') loop
             execute format('create trigger write_probe after insert or update or delete on %I
                             for each row execute function write_probe_note()', t);
           end loop;
         end $$;",
    )
    .execute(&world.owner)
    .await
    .unwrap();
}

impl Ledgerfx {
    pub(crate) fn w(&self) -> &World {
        &self.kit.world
    }

    /// Holds every insert into `table` for `ms` milliseconds, so requests that are sent together
    /// really overlap inside the database instead of finishing one after the other.
    pub(crate) async fn slow_inserts(&self, table: &str, ms: u32) {
        let sql = format!(
            "create function slow_{table}() returns trigger language plpgsql as $$
               begin perform pg_sleep({ms} / 1000.0); return new; end $$;
             create trigger slow before insert on {table}
               for each row execute function slow_{table}();"
        );
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
            .execute(&self.w().owner)
            .await
            .unwrap();
    }

    /// Removes what [`Ledgerfx::slow_inserts`] installed.
    pub(crate) async fn quick_inserts(&self, table: &str) {
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "drop trigger slow on {table}; drop function slow_{table}();"
        )))
        .execute(&self.w().owner)
        .await
        .unwrap();
    }

    pub(crate) async fn student(&self, n: u32) -> String {
        learner(self.w(), A, n, "Asha", None, None, "active").await
    }

    /// A signed-in request with an `Idempotency-Key`.
    pub(crate) async fn keyed(
        &self,
        path: &str,
        who: &str,
        key: &str,
        body: &Value,
    ) -> crate::finance_kit::support::Reply {
        self.w()
            .call(
                "POST",
                path,
                Some(who),
                &[("idempotency-key", key)],
                Some(body),
            )
            .await
    }

    /// Net debit (credit negative) of each account by code, from the tables directly.
    pub(crate) async fn nets(&self) -> BTreeMap<String, i64> {
        let rows: Vec<(String, i64)> = sqlx::query_as(
            "select a.code, (coalesce(sum(l.debit_minor), 0) - coalesce(sum(l.credit_minor), 0))::int8
               from ledger_account a
               left join ledger_line l on l.workspace_id = a.workspace_id and l.account_id = a.id
              where a.workspace_id = $1 group by a.code order by a.code",
        )
        .bind(A)
        .fetch_all(&self.w().owner)
        .await
        .unwrap();
        rows.into_iter().collect()
    }

    pub(crate) async fn journals(&self) -> i64 {
        self.w().count("select count(*) from ledger_journal").await
    }

    /// The state that a replayed request must leave alone.
    pub(crate) async fn footprint(&self) -> Vec<i64> {
        let mut seen = Vec::new();
        for table in [
            "ledger_journal",
            "ledger_line",
            "outbox_event",
            "record_activity",
            "idempotency_key",
            "fee_payment",
            "fee_charge",
            "fee_refund",
            "canteen_ledger",
            "pay_run",
        ] {
            seen.push(
                self.w()
                    .count(&format!("select count(*) from {table}"))
                    .await,
            );
        }
        seen.push(
            self.w()
                .count("select coalesce(sum(balance), 0) from canteen_wallet")
                .await,
        );
        seen
    }

    /// In every transaction that wrote to the ledger, the ledger was written after everything else:
    /// the business rows, the idempotency key, the activity entry, the outbox rows.
    pub(crate) async fn the_books_come_last(&self, when: &str) {
        let (with_books, late): (i64, i64) = sqlx::query_as(
            "select count(*)::int8, count(*) filter (where last_other > first_ledger)::int8
               from (select tx, min(n) filter (where ledger) as first_ledger,
                             max(n) filter (where not ledger) as last_other
                       from write_probe group by tx) t
              where first_ledger is not null",
        )
        .fetch_one(&self.w().owner)
        .await
        .unwrap();
        assert_eq!(
            late, 0,
            "{when}: {late} of {with_books} requests wrote after the books"
        );
    }

    /// Every journal balances in every currency and the trial balance's columns agree.
    pub(crate) async fn the_journals_balance(&self, when: &str) {
        self.the_books_come_last(when).await;
        let unbalanced = self
            .w()
            .count(
                "select count(*) from (select journal_id, currency from ledger_line
                   group by 1, 2 having sum(debit_minor) <> sum(credit_minor)) x",
            )
            .await;
        assert_eq!(unbalanced, 0, "{when}: every journal balances");
        let trial = self.w().get("/v1/ledger/trial-balance", &self.owner).await;
        assert_eq!(
            trial.body["balanced"],
            json!(true),
            "{when}: {}",
            trial.body
        );
    }

    /// Every journal balances, the receivable account is what the fee desk says is outstanding, and
    /// the wallet account is what the wallets hold.
    pub(crate) async fn the_books_agree(&self, when: &str) {
        self.the_journals_balance(when).await;
        let summary = self.w().get("/v1/fees/summary", &self.owner).await;
        let due = summary.body["due"].as_i64().unwrap();
        let nets = self.nets().await;
        assert_eq!(
            nets.get("1200").copied().unwrap_or(0),
            due,
            "{when}: receivable = fees summary due"
        );
        let mut tx = persistence::tenant::TenantTx::begin(&self.w().app_pool, A)
            .await
            .unwrap();
        let checks = api::ledger::entry::backfill::checks(tx.conn(), A)
            .await
            .unwrap();
        assert!(checks.agree(), "{when}: {checks:?}");
        assert_eq!(
            -nets.get("2100").copied().unwrap_or(0),
            checks.wallets_in_tables,
            "{when}: wallet account = wallets"
        );
    }
}
