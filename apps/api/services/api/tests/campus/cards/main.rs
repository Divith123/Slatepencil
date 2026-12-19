//! ID cards end to end on a private PostgreSQL: the real router, the real SQL, the unprivileged
//! database role with row-level security on (the cards' policies applied from
//! `rls/parts/campus/cards.sql`), sessions signed as the sign-in library signs them. Every case repeats a
//! scenario of the legacy `cards` and `card-scans` e2e specs. Each case runs on its own database.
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

mod issuing;
mod scanning;
mod setup;
mod upkeep;

use domain_campus::cards::code_of;
use http::StatusCode;
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::{Reply, World};

pub(crate) const A: &str = "w-aaaaaaaa";
pub(crate) const B: &str = "w-bbbbbbbb";

pub(crate) trait CountText {
    async fn count_text(&self, sql: &str) -> String;
}

impl CountText for World {
    async fn count_text(&self, sql: &str) -> String {
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned()))
            .fetch_one(&self.owner)
            .await
            .unwrap()
    }
}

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

/// Two institutions. In A: an admin, a gate, an accountant, a teacher and a parent, with two
/// students and two members of staff. In B: an owner and a student.
pub(crate) struct Fx {
    pub(crate) world: World,
    pub(crate) admin: String,
    pub(crate) gate: String,
    pub(crate) teacher: String,
    pub(crate) guardian: String,
    pub(crate) owner_b: String,
    pub(crate) asha: String,
    pub(crate) ben: String,
    pub(crate) other: String,
    pub(crate) mr_rao: String,
    pub(crate) ms_das: String,
}

pub(crate) async fn fixture(server: &TempPostgres) -> Fx {
    let world = World::new(server).await;
    sqlx::raw_sql(include_str!(
        "../../../../../crates/persistence/rls/parts/campus/cards.sql"
    ))
    .execute(&world.owner)
    .await
    .unwrap();
    let (founder_a, _) = world.person("founder-a").await;
    let (founder_b, owner_b) = world.person("founder-b").await;
    world.workspace(A, &founder_a).await;
    world.workspace(B, &founder_b).await;
    world.member(B, &founder_b, "owner").await;
    let (_, admin) = world.staff_member(A, "admin", "admin").await;
    let (_, gate) = world.staff_member(A, "gate", "gate").await;
    let (_, teacher) = world.staff_member(A, "teacher", "teacher").await;
    let (_, guardian) = world.staff_member(A, "guardian", "guardian").await;
    let asha = world.student(A, 1).await;
    let ben = world.student(A, 2).await;
    let other = world.student(B, 3).await;
    let mr_rao = staff(&world, A, 1, "Rao", "Math teacher").await;
    let ms_das = staff(&world, A, 2, "Das", "Librarian").await;
    Fx {
        world,
        admin,
        gate,
        teacher,
        guardian,
        owner_b,
        asha,
        ben,
        other,
        mr_rao,
        ms_das,
    }
}

async fn staff(world: &World, workspace: &str, n: u32, last: &str, designation: &str) -> String {
    let id = format!("00000000-0000-4000-8000-1{n:011}");
    sqlx::query("insert into staff_member (id, workspace_id, employee_id, first_name, last_name, designation) values ($1, $2, $3, 'Meera', $4, $5)")
        .bind(&id)
        .bind(workspace)
        .bind(format!("E-{n}"))
        .bind(last)
        .bind(designation)
        .execute(&world.owner)
        .await
        .unwrap();
    id
}

impl Fx {
    pub(crate) async fn template(&self, name: &str, holder: &str, months: i64) -> String {
        let made = self
            .world
            .post(
                "/v1/cards/templates",
                &self.admin,
                &json!({"name": name, "holder": holder, "validMonths": months, "accent": "sky", "footer": "Return if found"}),
            )
            .await;
        assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
        made.body["id"].as_str().unwrap().to_owned()
    }

    pub(crate) async fn zone(&self, name: &str, default_for: &str, open: bool) -> String {
        let made = self
            .world
            .post(
                "/v1/cards/zones",
                &self.admin,
                &json!({"name": name, "defaultFor": default_for, "open": open}),
            )
            .await;
        assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
        made.body["id"].as_str().unwrap().to_owned()
    }

    pub(crate) async fn issue(
        &self,
        kind: &str,
        holder: &str,
        template: &str,
        extra: Value,
    ) -> Reply {
        let mut body = json!({"holderKind": kind, "holderId": holder, "templateId": template});
        for (key, value) in extra.as_object().cloned().unwrap_or_default() {
            body[key] = value;
        }
        self.world.post("/v1/cards", &self.admin, &body).await
    }

    /// A card for a student, made and checked.
    pub(crate) async fn card(&self, holder: &str, template: &str) -> String {
        let made = self.issue("student", holder, template, json!({})).await;
        assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
        made.body["id"].as_str().unwrap().to_owned()
    }

    /// The code printed on a card, signed as the server signs it.
    #[allow(clippy::unused_self)] // a method, so the cases read `f.code(&card)`
    pub(crate) fn code(&self, card: &str) -> String {
        code_of(support::SECRET, A, card)
    }

    pub(crate) fn scan(&self, code: &str, zone: &str) -> impl Future<Output = Reply> + use<'_> {
        let body = json!({"code": code, "zoneId": zone});
        async move { self.world.post("/v1/scans/verify", &self.gate, &body).await }
    }

    pub(crate) async fn today(&self) -> String {
        sqlx::query_scalar("select (now() at time zone 'UTC')::date::text")
            .fetch_one(&self.world.owner)
            .await
            .unwrap()
    }

    pub(crate) async fn on(&self, offset: i32) -> String {
        sqlx::query_scalar("select ((now() at time zone 'UTC')::date + $1)::text")
            .bind(offset)
            .fetch_one(&self.world.owner)
            .await
            .unwrap()
    }
}

use std::future::Future;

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
async fn cards_end_to_end() {
    let server = std::sync::Arc::new(
        TempPostgres::start()
            .await
            .expect("a private PostgreSQL (set SLATEPENCIL_PG_BIN)"),
    );
    let mut failures = Vec::new();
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
            case!(setup::templates_and_zones);
            case!(issuing::issuing_a_card);
            case!(issuing::issuing_at_once);
            case!(issuing::replacing_a_card);
            case!(issuing::withdrawing_a_card);
            case!(upkeep::what_a_card_opens);
            case!(upkeep::finding_people_and_cards);
            case!(upkeep::printing);
            case!(scanning::a_card_that_opens_a_door);
            case!(scanning::a_card_that_does_not);
            case!(scanning::a_withdrawn_card);
            case!(scanning::a_withdrawal_and_a_scan_at_once);
            case!(scanning::reading_the_scans);
            case!(scanning::another_institution);
        })
        .await;
    assert!(
        failures.is_empty(),
        "{} failed:\n{}",
        failures.len(),
        failures.join("\n\n")
    );
}
