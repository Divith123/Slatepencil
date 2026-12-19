//! The gate end to end on a private PostgreSQL: the real router, the real SQL, the unprivileged
//! database role with row-level security on (the policies of `rls/parts/campus/gate.sql` and
//! `rls/parts/platform/bulk.sql`), sessions signed as the sign-in library signs them. Every case repeats a
//! scenario of the legacy `gate.e2e-spec.ts`, which the module for each group names. One test drives
//! the named cases so the cluster starts once and always stops.
//!
//! The legacy spec's "limits how fast passes can be tried" is not repeated: throttling is one layer
//! in front of the whole API and is not part of the routes.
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
mod handover;
mod holds;
mod log;
mod permissions;
mod races;
mod tenants;
mod visitors;
mod who;

use http::StatusCode;
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::{Reply, World};

pub(crate) const A: &str = "w-aaaaaaaa";
pub(crate) const B: &str = "w-bbbbbbbb";

/// Two schools. In A: an admin (the supervisor, who may decide who collects a child), a second admin,
/// a gate officer, a front desk, a teacher and a parent. In B: an owner.
pub(crate) struct Fx {
    pub(crate) world: World,
    pub(crate) admin: String,
    pub(crate) admin2: String,
    pub(crate) officer: String,
    pub(crate) desk: String,
    pub(crate) teacher: String,
    pub(crate) guardian: String,
    pub(crate) owner_b: String,
}

pub(crate) async fn fixture(server: &TempPostgres) -> Fx {
    let world = World::new(server).await;
    for part in [
        include_str!("../../../../../crates/persistence/rls/parts/campus/gate.sql"),
        include_str!("../../../../../crates/persistence/rls/parts/platform/bulk.sql"),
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
    let (_, admin2) = world.staff_member(A, "admin2", "admin").await;
    let (_, officer) = world.staff_member(A, "officer", "gate").await;
    let (_, desk) = world.staff_member(A, "desk", "front-desk").await;
    let (_, teacher) = world.staff_member(A, "teacher", "teacher").await;
    let (_, guardian) = world.staff_member(A, "guardian", "guardian").await;
    Fx {
        world,
        admin,
        admin2,
        officer,
        desk,
        teacher,
        guardian,
        owner_b,
    }
}

impl Fx {
    /// A student of A.
    pub(crate) async fn child(&self, first: &str, last: &str, admission: Option<&str>) -> String {
        self.child_in(A, first, last, admission).await
    }

    pub(crate) async fn child_in(
        &self,
        workspace: &str,
        first: &str,
        last: &str,
        admission: Option<&str>,
    ) -> String {
        let id = uuid::Uuid::new_v4().to_string();
        sqlx::query(
            "insert into student (id, workspace_id, first_name, last_name, admission_number)
             values ($1, $2, $3, $4, $5)",
        )
        .bind(&id)
        .bind(workspace)
        .bind(first)
        .bind(last)
        .bind(admission)
        .execute(&self.world.owner)
        .await
        .unwrap();
        id
    }

    /// A guardian on a child's record.
    pub(crate) async fn guardian_of(&self, child: &str, name: &str, relation: &str) -> String {
        let id = uuid::Uuid::new_v4().to_string();
        sqlx::query(
            "insert into guardian (id, student_id, name, relation, phone) values ($1, $2, $3, $4, '98450 11122')",
        )
        .bind(&id)
        .bind(child)
        .bind(name)
        .bind(relation)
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

    /// Says who may collect a child (as the admin), and returns the permission.
    pub(crate) async fn permit(&self, body: Value) -> Value {
        let made = self
            .world
            .post("/v1/pickups/permissions", &self.admin, &body)
            .await;
        assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
        made.body
    }

    /// A child with a mother who may collect them: `(child, guardian, permission)`.
    pub(crate) async fn authorised(&self, first: &str) -> (String, String, Value) {
        let child = self.child(first, "Nair", None).await;
        let mother = self.guardian_of(&child, "Meena Nair", "mother").await;
        let grant = self
            .permit(
                json!({"studentId": child, "effect": "allow", "guardianId": mother,
                           "idHint": "Aadhaar ending 4821"}),
            )
            .await;
        (child, mother, grant)
    }

    /// A bar on a person (as the admin).
    pub(crate) async fn bar(&self, child: &str, guardian: &str, note: &str) -> Value {
        self.permit(
            json!({"studentId": child, "effect": "deny", "guardianId": guardian, "note": note}),
        )
        .await
    }

    /// A handover at the gate (as the officer).
    pub(crate) async fn release(&self, body: Value) -> Reply {
        self.world
            .post("/v1/gate/pickup/release", &self.officer, &body)
            .await
    }

    /// A handover that must be answered, with its outcome.
    pub(crate) async fn handover(&self, body: Value) -> Value {
        let reply = self.release(body).await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
        reply.body
    }

    /// A visitor signed in without a pass (as the officer).
    pub(crate) async fn walk_in(&self, name: &str, extra: Value) -> Reply {
        let mut body = json!({"visitorName": name, "purpose": "Meeting"});
        for (key, value) in extra.as_object().cloned().unwrap_or_default() {
            body[key] = value;
        }
        self.world
            .post("/v1/gate/visits", &self.officer, &body)
            .await
    }

    /// A visit planned for a day (as the front desk): the pass and the appointment.
    pub(crate) async fn plan(&self, day: &str, extra: Value) -> Value {
        let mut body = json!({"visitorName": "Esha Rao", "purpose": "Admissions meeting",
                              "hostName": "Principal", "expectedOn": day});
        for (key, value) in extra.as_object().cloned().unwrap_or_default() {
            body[key] = value;
        }
        let made = self
            .world
            .post("/v1/gate/appointments", &self.desk, &body)
            .await;
        assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
        made.body
    }

    /// A pass presented at the gate (as the officer).
    pub(crate) async fn arrive(&self, pass: &str, extra: Value) -> Reply {
        let mut body = json!({"pass": pass});
        for (key, value) in extra.as_object().cloned().unwrap_or_default() {
            body[key] = value;
        }
        self.world
            .post("/v1/gate/visits/arrive", &self.officer, &body)
            .await
    }

    /// The child the search finds first, as the officer reads them.
    pub(crate) async fn lookup(&self, q: &str) -> Vec<Value> {
        let reply = self
            .world
            .get(&format!("/v1/gate/pickup/lookup?q={q}"), &self.officer)
            .await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
        reply.body["children"].as_array().unwrap().clone()
    }

    /// The holds waiting, or what happened today.
    pub(crate) async fn releases(&self, show: &str) -> Vec<Value> {
        let reply = self
            .world
            .get(&format!("/v1/gate/releases?show={show}"), &self.officer)
            .await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
        reply.body["releases"].as_array().unwrap().clone()
    }

    /// The security log, newest first.
    pub(crate) async fn log(&self, query: &str) -> Value {
        let reply = self
            .world
            .get(&format!("/v1/gate/log?{query}"), &self.officer)
            .await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
        reply.body
    }

    /// The kinds of the log's lines, newest first.
    pub(crate) async fn kinds(&self) -> Vec<String> {
        self.log("").await["events"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["kind"].as_str().unwrap().to_owned())
            .collect()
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
async fn the_gate_end_to_end() {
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
            case!(who::who_may_do_what);
            case!(visitors::signing_in_and_out);
            case!(visitors::a_badge_is_on_one_person);
            case!(visitors::finding_and_overstaying);
            case!(visitors::passes_issued_and_used);
            case!(visitors::passes_refused_with_the_reason);
            case!(visitors::planning_and_calling_off);
            case!(permissions::saying_who_may_collect);
            case!(permissions::windows_and_withdrawals);
            case!(permissions::finding_permissions);
            case!(handover::handing_a_child_over);
            case!(handover::holding_what_is_not_in_order);
            case!(handover::turning_a_barred_person_away);
            case!(handover::children_who_are_out_and_back);
            case!(handover::looking_a_child_up);
            case!(holds::a_supervisor_decides);
            case!(holds::what_a_supervisor_cannot_do);
            case!(log::the_security_log);
            case!(who::the_day_of_a_gate);
            case!(who::errors_in_plain_words);
            case!(who::the_clock_is_the_schools);
            case!(who::stamps_are_utc_whatever_the_database_zone);
            case!(tenants::another_institution);
            case!(races::many_at_once);
            case!(races::actions_take_their_row_first);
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
