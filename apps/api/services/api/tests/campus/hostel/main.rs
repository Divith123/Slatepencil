//! The hostel end to end on a private PostgreSQL: the real router, the real SQL, the unprivileged
//! database role with row-level security on (the policies of `rls/parts/campus/hostel.sql`), sessions
//! signed as the sign-in library signs them. Every case repeats a scenario of the legacy
//! `hostel.e2e-spec.ts`, which the module for each group names. One test drives the named cases so
//! the cluster starts once and always stops.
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

mod atomic;
mod beds;
mod leaves;
mod races;
mod roll;
mod tenants;
mod tree;

use http::StatusCode;
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::{Reply, World};

pub(crate) const A: &str = "w-aaaaaaaa";
pub(crate) const B: &str = "w-bbbbbbbb";

/// Two schools. In A: an admin (the warden's office: every hostel permission), a front desk, a gate
/// officer, a teacher and a parent. In B: an owner.
pub(crate) struct Fx {
    pub(crate) world: World,
    pub(crate) admin: String,
    pub(crate) desk: String,
    pub(crate) gate: String,
    pub(crate) teacher: String,
    pub(crate) guardian: String,
    pub(crate) owner_b: String,
}

pub(crate) async fn fixture(server: &TempPostgres) -> Fx {
    let world = World::new(server).await;
    sqlx::raw_sql(sqlx::AssertSqlSafe(
        include_str!("../../../../../crates/persistence/rls/parts/campus/hostel.sql").to_owned(),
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
    let (_, desk) = world.staff_member(A, "desk", "front-desk").await;
    let (_, gate) = world.staff_member(A, "gate", "gate").await;
    let (_, teacher) = world.staff_member(A, "teacher", "teacher").await;
    let (_, guardian) = world.staff_member(A, "guardian", "guardian").await;
    Fx {
        world,
        admin,
        desk,
        gate,
        teacher,
        guardian,
        owner_b,
    }
}

/// One building with one room: the building's id, the room's and the beds'.
pub(crate) struct Hostel {
    pub(crate) building: String,
    pub(crate) room: String,
    pub(crate) beds: Vec<String>,
}

impl Fx {
    /// A student of A.
    pub(crate) async fn student(&self, name: &str) -> String {
        self.student_in(A, name, "active").await
    }

    pub(crate) async fn student_in(&self, workspace: &str, name: &str, status: &str) -> String {
        let id = uuid::Uuid::new_v4().to_string();
        sqlx::query(
            "insert into student (id, workspace_id, first_name, status) values ($1, $2, $3, $4)",
        )
        .bind(&id)
        .bind(workspace)
        .bind(name)
        .bind(status)
        .execute(&self.world.owner)
        .await
        .unwrap();
        id
    }

    /// Today at the school (it keeps UTC), `YYYY-MM-DD`, moved by `days`.
    pub(crate) async fn day(&self, days: i32) -> String {
        sqlx::query_scalar("select ((now() at time zone 'utc')::date + $1::int)::text")
            .bind(days)
            .fetch_one(&self.world.owner)
            .await
            .unwrap()
    }

    /// A building with one room 101 of `beds` beds, made through the routes.
    pub(crate) async fn hostel(&self, beds: i64, code: &str) -> Hostel {
        let built = self
            .world
            .post(
                "/v1/hostel/buildings",
                &self.admin,
                &json!({"name": format!("Block {code}"), "code": code}),
            )
            .await;
        assert_eq!(built.status, StatusCode::CREATED, "{}", built.body);
        let building = built.body["id"].as_str().unwrap().to_owned();
        let roomed = self
            .world
            .post(
                "/v1/hostel/rooms",
                &self.admin,
                &json!({"buildingId": building, "label": "101", "beds": beds}),
            )
            .await;
        assert_eq!(roomed.status, StatusCode::CREATED, "{}", roomed.body);
        let room = &roomed.body["rooms"][0];
        Hostel {
            building,
            room: room["id"].as_str().unwrap().to_owned(),
            beds: room["beds"]
                .as_array()
                .unwrap()
                .iter()
                .map(|b| b["id"].as_str().unwrap().to_owned())
                .collect(),
        }
    }

    /// A bed given to a resident (as the admin).
    pub(crate) async fn check_in(&self, student: &str, bed: &str) -> Reply {
        self.world
            .post(
                "/v1/hostel/allocations",
                &self.admin,
                &json!({"studentId": student, "bedId": bed}),
            )
            .await
    }

    /// A bed that must be given: the stay.
    pub(crate) async fn housed(&self, student: &str, bed: &str) -> Value {
        let made = self.check_in(student, bed).await;
        assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
        made.body
    }

    pub(crate) async fn open_stays(&self, bed: &str) -> i64 {
        self.world
            .count(&format!(
                "select count(*) from hostel_allocation where bed_id = '{bed}' and ended_on is null"
            ))
            .await
    }

    /// A leave asked for (as the admin).
    pub(crate) async fn ask_leave(&self, student: &str, from: i32, to: i32) -> Reply {
        self.world
            .post(
                "/v1/hostel/leaves",
                &self.admin,
                &json!({"studentId": student, "leavesOn": self.day(from).await, "returnsOn": self.day(to).await}),
            )
            .await
    }

    pub(crate) async fn buildings(&self) -> Vec<Value> {
        self.world
            .get("/v1/hostel/buildings", &self.admin)
            .await
            .body["buildings"]
            .as_array()
            .unwrap()
            .clone()
    }
}

/// Runs `action` while another transaction holds the row `id` of `table` in the one way that only an
/// explicit row lock (`for update`) conflicts with. The action must still be waiting after 400 ms,
/// and completes once the row is let go. A handler that does not take the row first does not wait.
pub(crate) async fn waits_for_row<T>(
    f: &Fx,
    table: &str,
    id: &str,
    action: impl std::future::Future<Output = T>,
) -> T {
    let mut tx = f.world.owner.begin().await.unwrap();
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "select 1 from {table} where id = $1 for no key update"
    )))
    .bind(id)
    .fetch_all(&mut *tx)
    .await
    .unwrap();
    let mut action = Box::pin(action);
    let early = tokio::time::timeout(std::time::Duration::from_millis(400), action.as_mut()).await;
    assert!(early.is_err(), "it did not wait for the row of {table}");
    tx.commit().await.unwrap();
    action.await
}

/// What a reply said.
pub(crate) fn said(reply: &Reply) -> &str {
    reply.body["message"].as_str().unwrap_or_default()
}

/// What a failed case said.
fn why(error: tokio::task::JoinError) -> String {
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
async fn the_hostel_end_to_end() {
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
                failures.push(format!("{}: {}", stringify!($name), why(error)));
            }
        }};
    }
    tokio::task::LocalSet::new()
        .run_until(async {
            case!(tenants::who_may_do_what);
            case!(tree::the_rooms_and_beds);
            case!(tree::switching_off_and_deleting);
            case!(beds::giving_beds);
            case!(beds::finding_stays);
            case!(beds::moving_a_resident);
            case!(beds::ending_a_stay);
            case!(roll::tonights_roll);
            case!(leaves::asking_and_deciding);
            case!(leaves::listing_and_overlaps);
            case!(tenants::a_night_through_the_routes);
            case!(tenants::another_institution);
            case!(races::many_at_once);
            case!(races::actions_take_their_row_first);
            case!(roll::the_night_is_the_schools);
            case!(atomic::a_failure_keeps_nothing);
        })
        .await;
    assert!(
        failures.is_empty(),
        "{} failed:\n{}",
        failures.len(),
        failures.join("\n\n")
    );
}
