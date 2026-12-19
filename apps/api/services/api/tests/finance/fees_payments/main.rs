//! The fee receipt slice, end to end on a private PostgreSQL: the real router, the real SQL, the
//! unprivileged database role (so row-level security is on), sessions signed as the sign-in
//! library signs them. One test drives named cases so the cluster starts once and always stops.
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

mod desk;
mod door;
mod money;
mod tenancy;

use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::World;

pub(crate) const A: &str = "w-aaaaaaaa";
pub(crate) const B: &str = "w-bbbbbbbb";

/// Two institutions. In A: an owner, an accountant, a teacher, a parent. In B: an owner.
pub(crate) struct Fixture {
    pub(crate) world: World,
    pub(crate) accountant: String,
    pub(crate) accountant_member: String,
    pub(crate) second: String,
    pub(crate) teacher: String,
    pub(crate) guardian: String,
    pub(crate) owner_b: String,
    pub(crate) student: String,
    pub(crate) jan: String,
    pub(crate) feb: String,
}

pub(crate) async fn fixture(server: &TempPostgres) -> Fixture {
    let world = World::new(server).await;
    let (founder_a, _) = world.person("founder-a").await;
    let (acct, accountant) = world.person("accountant").await;
    let (tch, teacher) = world.person("teacher").await;
    let (gdn, guardian) = world.person("guardian").await;
    let (founder_b, owner_b) = world.person("founder-b").await;
    world.workspace(A, &founder_a).await;
    world.workspace(B, &founder_b).await;
    let accountant_member = world.member(A, &acct, "accountant").await;
    let (second_user, second) = world.person("second").await;
    world.member(A, &second_user, "accountant").await;
    world.member(A, &tch, "teacher").await;
    world.member(A, &gdn, "guardian").await;
    world.member(B, &founder_b, "owner").await;
    let student = world.student(A, 1).await;
    let jan = world
        .charge(A, &student, 1, "Tuition term 1", 3000, "2026-01-10")
        .await;
    let feb = world
        .charge(A, &student, 2, "Tuition term 2", 4000, "2026-02-10")
        .await;
    Fixture {
        world,
        accountant,
        accountant_member,
        second,
        teacher,
        guardian,
        owner_b,
        student,
        jan,
        feb,
    }
}

pub(crate) fn pay(student: &str, amount: i64) -> Value {
    json!({"studentId": student, "amount": amount, "method": "cash"})
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn fee_receipts_end_to_end() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    macro_rules! case {
        ($name:path) => {{
            let f = fixture(&server).await;
            $name(&f).await;
        }};
    }
    case!(door::probes_and_the_door);
    case!(door::request_ids_are_kept_when_sane_and_replaced_when_not);
    case!(door::malformed_requests_and_unknown_ids);
    case!(door::a_database_that_is_down_is_a_503_not_a_500_and_not_a_leak);
    case!(door::who_may_enter);
    case!(money::recording_a_payment);
    case!(money::rules_and_messages);
    case!(tenancy::another_institution_sees_nothing);
    case!(tenancy::the_application_isolates_tenants_on_its_own);
    case!(money::a_retry_is_not_a_second_payment);
    case!(money::no_overspending_under_pressure);
    case!(money::all_or_nothing);
    case!(desk::reconciliation);
    case!(desk::voiding);
    case!(desk::refunds_wait_for_a_second_person);
    case!(desk::refunds_in_pieces);
    case!(desk::refunds_racing);
    case!(desk::refund_edges);
    case!(desk::listing_and_figures);
    case!(desk::bad_bodies);
    case!(tenancy::the_contract_is_published_and_private_by_default);
}
