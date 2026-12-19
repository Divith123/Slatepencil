//! The canteen end to end on a private PostgreSQL: the real router, the real SQL, the unprivileged
//! database role with row-level security on (the canteen's policies applied from
//! `rls/parts/campus/canteen.sql`), sessions signed as the sign-in library signs them. Every case repeats a
//! scenario of the legacy `canteen-counter` and `canteen-books` e2e specs. One test drives the named
//! cases so the cluster starts once and always stops.
//!
//! Needs the PostgreSQL binaries (`SLATEPENCIL_PG_BIN`, for example
//! `/opt/homebrew/opt/postgresql@18/bin`).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[path = "../../support/mod.rs"]
mod support;

mod books;
mod counter;
mod money;
mod plans;
mod races;
mod setup;

use std::future::Future;

use http::StatusCode;
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::{Reply, World};

pub(crate) trait Put {
    async fn put(&self, path: &str, cookie: &str, body: &Value) -> Reply;
}

impl Put for World {
    async fn put(&self, path: &str, cookie: &str, body: &Value) -> Reply {
        self.call(
            "PUT",
            path,
            Some(cookie),
            &[("content-type", "application/json")],
            Some(body),
        )
        .await
    }
}

pub(crate) const A: &str = "w-aaaaaaaa";
pub(crate) const B: &str = "w-bbbbbbbb";

/// Two institutions. In A: an admin, a till (the `canteen` role), an accountant, a teacher and a
/// parent, with two students. In B: an owner and a student.
pub(crate) struct Fx {
    pub(crate) world: World,
    pub(crate) admin: String,
    pub(crate) till: String,
    pub(crate) accountant: String,
    pub(crate) teacher: String,
    pub(crate) guardian: String,
    pub(crate) owner_b: String,
    pub(crate) asha: String,
    pub(crate) ben: String,
    pub(crate) other: String,
}

pub(crate) async fn fixture(server: &TempPostgres) -> Fx {
    let world = World::new(server).await;
    for part in [
        include_str!("../../../../../crates/persistence/rls/parts/campus/canteen.sql"),
        // Nothing may ever change or delete a line of the ledger: the database says so here, so a
        // code path that tried would fail the case that reached it.
        "create function ledger_is_immutable() returns trigger language plpgsql as
         $$ begin raise exception 'the ledger is never changed'; end $$;
         create trigger ledger_never_updated before update or delete on canteen_ledger
         for each row execute function ledger_is_immutable();",
    ] {
        sqlx::raw_sql(sqlx::AssertSqlSafe(part.to_owned()))
            .execute(&world.owner)
            .await
            .unwrap();
    }
    let (founder_a, _) = world.person("founder-a").await;
    let (founder_b, owner_b) = world.person("founder-b").await;
    world.workspace(A, &founder_a).await;
    world.workspace(B, &founder_b).await;
    world.member(B, &founder_b, "owner").await;
    let (_, admin) = world.staff_member(A, "admin", "admin").await;
    let (_, till) = world.staff_member(A, "till", "canteen").await;
    let (_, accountant) = world.staff_member(A, "accountant", "accountant").await;
    let (_, teacher) = world.staff_member(A, "teacher", "teacher").await;
    let (_, guardian) = world.staff_member(A, "guardian", "guardian").await;
    let asha = world.student(A, 1).await;
    let ben = world.student(A, 2).await;
    let other = world.student(B, 3).await;
    Fx {
        world,
        admin,
        till,
        accountant,
        teacher,
        guardian,
        owner_b,
        asha,
        ben,
        other,
    }
}

impl Fx {
    /// A dish on the menu; extra fields override the defaults. Returns its id.
    pub(crate) async fn dish(&self, name: &str, slot: &str, price: i64, extra: Value) -> String {
        let mut body = json!({
            "name": name, "slot": slot, "price": price, "allergens": [], "diets": [],
            "checked": true, "planMeal": false, "available": true,
        });
        for (key, value) in extra.as_object().cloned().unwrap_or_default() {
            body[key] = value;
        }
        let made = self.world.post("/v1/menus/items", &self.admin, &body).await;
        assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
        made.body["id"].as_str().unwrap().to_owned()
    }

    /// Puts money in a wallet at the counter.
    pub(crate) async fn fund(&self, student: &str, amount: i64) {
        let reply = self
            .world
            .post(
                "/v1/canteen/topups",
                &self.till,
                &json!({"studentId": student, "amount": amount, "method": "cash"}),
            )
            .await;
        assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    }

    /// An order at the till.
    pub(crate) fn order<'a>(
        &'a self,
        student: &str,
        lines: &[(&str, i64)],
        key: Option<&str>,
    ) -> impl Future<Output = Reply> + use<'a> {
        let lines: Vec<Value> = lines
            .iter()
            .map(|(item, qty)| json!({"itemId": item, "qty": qty}))
            .collect();
        let mut body = json!({"studentId": student, "lines": lines});
        if let Some(key) = key {
            body["clientRequestId"] = json!(key);
        }
        async move {
            self.world
                .post("/v1/canteen/orders", &self.till, &body)
                .await
        }
    }

    /// What the wallet holds, read as the till reads it.
    pub(crate) async fn balance(&self, student: &str) -> i64 {
        self.world
            .count(&format!(
                "select coalesce((select balance from canteen_wallet where student_id = '{student}'), 0)"
            ))
            .await
    }

    /// How many ledger lines there are of a kind.
    pub(crate) async fn lines(&self, kind: &str) -> i64 {
        self.world
            .count(&format!(
                "select count(*) from canteen_ledger where kind = '{kind}'"
            ))
            .await
    }

    /// Whether the books agree with themselves.
    pub(crate) async fn books_agree(&self) {
        let books = self
            .world
            .get("/v1/wallets/reconciliation", &self.accountant)
            .await;
        assert_eq!(books.status, StatusCode::OK, "{}", books.body);
        assert_eq!(books.body["problems"], json!([]), "the books must agree");
    }
}

/// What a failed case said.
fn said(error: tokio::task::JoinError) -> String {
    match error.try_into_panic() {
        Ok(panic) => panic
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| panic.downcast_ref::<&str>().map(|s| (*s).to_owned()))
            .unwrap_or_else(|| "a panic".to_owned()),
        Err(error) => error.to_string(),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_canteen_end_to_end() {
    let server = std::sync::Arc::new(
        TempPostgres::start()
            .await
            .expect("a private PostgreSQL (set SLATEPENCIL_PG_BIN)"),
    );
    let mut failures = Vec::new();
    // Each case runs on its own task and its own database, so one failing does not hide the rest.
    macro_rules! case {
        ($name:path) => {{
            let server = server.clone();
            let run = tokio::task::spawn_local(async move {
                let f = fixture(&server).await;
                $name(&f).await;
            });
            if let Err(error) = run.await {
                failures.push(format!("{}: {}", stringify!($name), said(error)));
            }
        }};
    }
    tokio::task::LocalSet::new()
        .run_until(async {
            case!(setup::who_may_do_what);
            case!(setup::menus_and_plans_on_offer);
            case!(setup::diet_records);
            case!(counter::taking_an_order);
            case!(counter::declined_and_refused);
            case!(counter::what_a_student_must_not_eat);
            case!(counter::an_order_sent_twice);
            case!(money::topups);
            case!(money::refunds);
            case!(money::corrections_and_limits);
            case!(plans::meal_plans);
            case!(plans::plans_at_the_counter);
            case!(races::many_orders_on_one_wallet);
            case!(races::portions_and_numbers);
            case!(races::one_refund_for_many_clicks);
            case!(books::the_books_and_the_log);
            case!(books::a_failure_keeps_nothing);
            case!(books::another_institution);
        })
        .await;
    assert!(
        failures.is_empty(),
        "{} failed:\n{}",
        failures.len(),
        failures.join("\n\n")
    );
}
