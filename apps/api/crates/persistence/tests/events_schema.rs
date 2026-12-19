//! The events and clubs tables hold their own rules: whatever the application does, the database
//! refuses a registration for nobody or for two people, a second place for the same person, a
//! present mark on a waiting-list entry, an event that ends before it starts, and a read or write
//! across institutions. Run on a private PostgreSQL, as the unprivileged role that carries the
//! row-level security.
//!
//! Needs the PostgreSQL binaries: put them on `PATH` or set `SLATEPENCIL_PG_BIN`.

#![cfg(feature = "testing")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use persistence::{tenant::TenantTx, testing::TempPostgres};
use sqlx::{PgPool, postgres::PgPoolOptions};

const A: &str = "w-aaaaaaaa";
const B: &str = "w-bbbbbbbb";

async fn seed(owner: &PgPool, workspace: &str) {
    let user = format!("u-{workspace}");
    sqlx::query("insert into \"user\" (id, name, email) values ($1, 'Tester', $2)")
        .bind(&user)
        .bind(format!("{user}@example.test"))
        .execute(owner)
        .await
        .unwrap();
    sqlx::query("insert into workspace (id, user_id, name) values ($1, $2, 'School')")
        .bind(workspace)
        .bind(&user)
        .execute(owner)
        .await
        .unwrap();
    for (table, id) in [("student", "s1"), ("student", "s2"), ("staff_member", "t1")] {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "insert into {table} (id, workspace_id, first_name) values ($1, $2, 'Asha')"
        )))
        .bind(format!("{workspace}-{id}"))
        .bind(workspace)
        .execute(owner)
        .await
        .unwrap();
    }
}

async fn event(owner: &PgPool, workspace: &str, id: &str, extra: &str) -> Result<(), sqlx::Error> {
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into event (id, workspace_id, title, starts_on, ends_on {}) values ($1, $2, 'Sports day',
         '2026-12-05', '2026-12-06' {})",
        if extra.is_empty() { "" } else { ", status, published_at" },
        if extra.is_empty() { "" } else { extra },
    )))
    .bind(id)
    .bind(workspace)
    .execute(owner)
    .await
    .map(|_| ())
}

/// A registration to insert: who, for what, and whether they hold a place and have arrived.
struct Reg<'a> {
    id: &'a str,
    workspace: &'a str,
    event: &'a str,
    student: Option<&'a str>,
    staff: Option<&'a str>,
    status: &'a str,
    present: bool,
}

async fn register(owner: &PgPool, reg: Reg<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into event_registration (id, workspace_id, event_id, student_id, staff_id, status, checked_in_at)
         values ($1, $2, $3, $4, $5, $6, case when $7 then now() end)",
    )
    .bind(reg.id)
    .bind(reg.workspace)
    .bind(reg.event)
    .bind(reg.student)
    .bind(reg.staff)
    .bind(reg.status)
    .bind(reg.present)
    .execute(owner)
    .await
    .map(|_| ())
}

fn violates(result: Result<(), sqlx::Error>, constraint: &str) -> bool {
    match result {
        Err(sqlx::Error::Database(e)) => e.constraint() == Some(constraint),
        _ => false,
    }
}

async fn a_registration_is_for_exactly_one_existing_person(server: &TempPostgres) {
    let db = server.fresh_database().await.unwrap();
    let owner = server.owner_pool(&db).await.unwrap();
    seed(&owner, A).await;
    event(&owner, A, "e1", "").await.unwrap();
    let nobody = register(
        &owner,
        Reg {
            id: "r0",
            workspace: A,
            event: "e1",
            student: None,
            staff: None,
            status: "registered",
            present: false,
        },
    )
    .await;
    assert!(violates(nobody, "event_registration_person_check"));
    let two = register(
        &owner,
        Reg {
            id: "r0",
            workspace: A,
            event: "e1",
            student: Some("w-aaaaaaaa-s1"),
            staff: Some("w-aaaaaaaa-t1"),
            status: "registered",
            present: false,
        },
    )
    .await;
    assert!(violates(two, "event_registration_person_check"));
    register(
        &owner,
        Reg {
            id: "r1",
            workspace: A,
            event: "e1",
            student: Some("w-aaaaaaaa-s1"),
            staff: None,
            status: "registered",
            present: false,
        },
    )
    .await
    .unwrap();
    register(
        &owner,
        Reg {
            id: "r2",
            workspace: A,
            event: "e1",
            student: None,
            staff: Some("w-aaaaaaaa-t1"),
            status: "registered",
            present: false,
        },
    )
    .await
    .unwrap();
    let ghost = register(
        &owner,
        Reg {
            id: "r3",
            workspace: A,
            event: "e1",
            student: Some("no-such-student"),
            staff: None,
            status: "registered",
            present: false,
        },
    )
    .await;
    assert!(matches!(ghost, Err(sqlx::Error::Database(ref e)) if e.is_foreign_key_violation()));
}

async fn a_person_holds_one_place_per_event_whichever_way_they_are_found(server: &TempPostgres) {
    let db = server.fresh_database().await.unwrap();
    let owner = server.owner_pool(&db).await.unwrap();
    seed(&owner, A).await;
    event(&owner, A, "e1", "").await.unwrap();
    event(&owner, A, "e2", "").await.unwrap();
    register(
        &owner,
        Reg {
            id: "r1",
            workspace: A,
            event: "e1",
            student: Some("w-aaaaaaaa-s1"),
            staff: None,
            status: "registered",
            present: false,
        },
    )
    .await
    .unwrap();
    let twice = register(
        &owner,
        Reg {
            id: "r2",
            workspace: A,
            event: "e1",
            student: Some("w-aaaaaaaa-s1"),
            staff: None,
            status: "waitlisted",
            present: false,
        },
    )
    .await;
    assert!(violates(twice, "event_registration_student_key"));
    register(
        &owner,
        Reg {
            id: "r3",
            workspace: A,
            event: "e2",
            student: Some("w-aaaaaaaa-s1"),
            staff: None,
            status: "registered",
            present: false,
        },
    )
    .await
    .unwrap();
    register(
        &owner,
        Reg {
            id: "r4",
            workspace: A,
            event: "e1",
            student: None,
            staff: Some("w-aaaaaaaa-t1"),
            status: "registered",
            present: false,
        },
    )
    .await
    .unwrap();
    let staff_twice = register(
        &owner,
        Reg {
            id: "r5",
            workspace: A,
            event: "e1",
            student: None,
            staff: Some("w-aaaaaaaa-t1"),
            status: "registered",
            present: false,
        },
    )
    .await;
    assert!(violates(staff_twice, "event_registration_staff_key"));
}

async fn only_someone_who_holds_a_place_can_be_marked_present(server: &TempPostgres) {
    let db = server.fresh_database().await.unwrap();
    let owner = server.owner_pool(&db).await.unwrap();
    seed(&owner, A).await;
    event(&owner, A, "e1", "").await.unwrap();
    let waiting = register(
        &owner,
        Reg {
            id: "r1",
            workspace: A,
            event: "e1",
            student: Some("w-aaaaaaaa-s1"),
            staff: None,
            status: "waitlisted",
            present: true,
        },
    )
    .await;
    assert!(violates(waiting, "event_registration_present_check"));
    register(
        &owner,
        Reg {
            id: "r2",
            workspace: A,
            event: "e1",
            student: Some("w-aaaaaaaa-s1"),
            staff: None,
            status: "registered",
            present: true,
        },
    )
    .await
    .unwrap();
    let unknown = register(
        &owner,
        Reg {
            id: "r3",
            workspace: A,
            event: "e1",
            student: Some("w-aaaaaaaa-s2"),
            staff: None,
            status: "maybe",
            present: false,
        },
    )
    .await;
    assert!(violates(unknown, "event_registration_status_check"));
}

async fn an_event_keeps_its_days_its_status_and_its_closing_day_in_order(server: &TempPostgres) {
    let db = server.fresh_database().await.unwrap();
    let owner = server.owner_pool(&db).await.unwrap();
    seed(&owner, A).await;
    let backwards = sqlx::query(
        "insert into event (id, workspace_id, title, starts_on, ends_on) values ('e0', $1, 'x', '2026-12-06', '2026-12-05')",
    )
    .bind(A)
    .execute(&owner)
    .await
    .map(|_| ());
    assert!(violates(backwards, "event_days_check"));
    let late_close = sqlx::query(
        "insert into event (id, workspace_id, title, starts_on, ends_on, closes_on) values ('e0', $1, 'x', '2026-12-05', '2026-12-06', '2026-12-07')",
    )
    .bind(A)
    .execute(&owner)
    .await
    .map(|_| ());
    assert!(violates(late_close, "event_closes_check"));
    // A draft has not been published; anything else has.
    let published_without_date = event(&owner, A, "e1", ", 'published', null").await;
    assert!(violates(published_without_date, "event_published_check"));
    let draft_with_date = event(&owner, A, "e2", ", 'draft', now()").await;
    assert!(violates(draft_with_date, "event_published_check"));
    event(&owner, A, "e3", ", 'published', now()")
        .await
        .unwrap();
    let cancelled_without_date = event(&owner, A, "e4", ", 'cancelled', now()").await;
    assert!(violates(cancelled_without_date, "event_cancelled_check"));
    let no_such_kind = sqlx::query(
        "insert into event (id, workspace_id, title, kind, starts_on, ends_on) values ('e5', $1, 'x', 'party', '2026-12-05', '2026-12-05')",
    )
    .bind(A)
    .execute(&owner)
    .await
    .map(|_| ());
    assert!(violates(no_such_kind, "event_kind_check"));
    let no_capacity = sqlx::query(
        "insert into event (id, workspace_id, title, capacity, starts_on, ends_on) values ('e6', $1, 'x', 0, '2026-12-05', '2026-12-05')",
    )
    .bind(A)
    .execute(&owner)
    .await
    .map(|_| ());
    assert!(violates(no_capacity, "event_capacity_check"));
}

async fn two_live_clubs_cannot_share_a_name_but_an_archived_one_frees_it(server: &TempPostgres) {
    let db = server.fresh_database().await.unwrap();
    let owner = server.owner_pool(&db).await.unwrap();
    seed(&owner, A).await;
    seed(&owner, B).await;
    let club = |id: &'static str,
                workspace: &'static str,
                name: &'static str,
                status: &'static str| {
        let owner = owner.clone();
        async move {
            sqlx::query("insert into club (id, workspace_id, name, status) values ($1, $2, $3, $4)")
                .bind(id)
                .bind(workspace)
                .bind(name)
                .bind(status)
                .execute(&owner)
                .await
                .map(|_| ())
        }
    };
    club("c1", A, "Chess club", "active").await.unwrap();
    assert!(violates(
        club("c2", A, "CHESS CLUB", "active").await,
        "club_name_key"
    ));
    club("c3", B, "Chess club", "active").await.unwrap();
    club("c4", A, "Chess club", "archived").await.unwrap();
    sqlx::query("update club set status = 'archived' where id = 'c1'")
        .execute(&owner)
        .await
        .unwrap();
    club("c5", A, "Chess club", "active").await.unwrap();
    let member = |student: &'static str, role: &'static str| {
        let owner = owner.clone();
        async move {
            sqlx::query("insert into club_member (club_id, student_id, workspace_id, role, joined_on) values ('c5', $1, $2, $3, '2026-07-01')")
                .bind(student)
                .bind(A)
                .bind(role)
                .execute(&owner)
                .await
                .map(|_| ())
        }
    };
    member("w-aaaaaaaa-s1", "captain").await.unwrap();
    assert!(
        matches!(member("w-aaaaaaaa-s1", "member").await, Err(sqlx::Error::Database(ref e)) if e.is_unique_violation())
    );
    assert!(violates(
        member("w-aaaaaaaa-s2", "president").await,
        "club_member_role_check"
    ));
}

async fn removing_an_event_or_a_person_removes_only_what_hangs_on_them(server: &TempPostgres) {
    let db = server.fresh_database().await.unwrap();
    let owner = server.owner_pool(&db).await.unwrap();
    seed(&owner, A).await;
    event(&owner, A, "e1", "").await.unwrap();
    register(
        &owner,
        Reg {
            id: "r1",
            workspace: A,
            event: "e1",
            student: Some("w-aaaaaaaa-s1"),
            staff: None,
            status: "registered",
            present: false,
        },
    )
    .await
    .unwrap();
    register(
        &owner,
        Reg {
            id: "r2",
            workspace: A,
            event: "e1",
            student: Some("w-aaaaaaaa-s2"),
            staff: None,
            status: "registered",
            present: false,
        },
    )
    .await
    .unwrap();
    sqlx::query("delete from student where id = 'w-aaaaaaaa-s1'")
        .execute(&owner)
        .await
        .unwrap();
    let left: i64 = sqlx::query_scalar("select count(*) from event_registration")
        .fetch_one(&owner)
        .await
        .unwrap();
    assert_eq!(left, 1);
    sqlx::query("delete from event where id = 'e1'")
        .execute(&owner)
        .await
        .unwrap();
    let left: i64 = sqlx::query_scalar("select count(*) from event_registration")
        .fetch_one(&owner)
        .await
        .unwrap();
    assert_eq!(left, 0);
}

async fn one_institution_never_sees_or_writes_another_institutions_rows(server: &TempPostgres) {
    let db = server.fresh_database().await.unwrap();
    let owner = server.owner_pool(&db).await.unwrap();
    seed(&owner, A).await;
    seed(&owner, B).await;
    event(&owner, A, "ea", "").await.unwrap();
    event(&owner, B, "eb", "").await.unwrap();
    register(
        &owner,
        Reg {
            id: "ra",
            workspace: A,
            event: "ea",
            student: Some("w-aaaaaaaa-s1"),
            staff: None,
            status: "registered",
            present: false,
        },
    )
    .await
    .unwrap();
    sqlx::query(
        "insert into club (id, workspace_id, name) values ('ca', $1, 'Chess'), ('cb', $2, 'Chess')",
    )
    .bind(A)
    .bind(B)
    .execute(&owner)
    .await
    .unwrap();
    for (club, workspace, student) in [("ca", A, "w-aaaaaaaa-s1"), ("cb", B, "w-bbbbbbbb-s1")] {
        sqlx::query(
            "insert into club_member (club_id, student_id, workspace_id, joined_on) values ($1, $2, $3, '2026-07-01')",
        )
        .bind(club)
        .bind(student)
        .bind(workspace)
        .execute(&owner)
        .await
        .unwrap();
    }
    let app = PgPoolOptions::new()
        .max_connections(2)
        .connect(&server.app_url(&db))
        .await
        .unwrap();
    for table in ["event", "event_registration", "club", "club_member"] {
        let mut tx = TenantTx::begin(&app, B).await.unwrap();
        let seen: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "select count(*) from {table} where workspace_id = 'w-aaaaaaaa'"
        )))
        .fetch_one(tx.conn())
        .await
        .unwrap();
        assert_eq!(seen, 0, "{table}: institution B read institution A's rows");
    }
    // Writing a row that belongs to the other institution is refused, even with a valid parent.
    let mut tx = TenantTx::begin(&app, B).await.unwrap();
    let forged = sqlx::query(
        "insert into event (id, workspace_id, title, starts_on, ends_on) values ('forged', 'w-aaaaaaaa', 'x', '2026-12-05', '2026-12-05')",
    )
    .execute(tx.conn())
    .await;
    assert!(
        matches!(forged, Err(sqlx::Error::Database(ref e)) if e.message().contains("row-level security"))
    );
    drop(tx);
    // Without naming an institution at all, nothing is visible.
    let none: i64 = sqlx::query_scalar("select count(*) from event")
        .fetch_one(&app)
        .await
        .unwrap();
    assert_eq!(none, 0);
    // Changing another institution's event touches no row.
    let mut tx = TenantTx::begin(&app, B).await.unwrap();
    let touched = sqlx::query("update event set title = 'stolen' where id = 'ea'")
        .execute(tx.conn())
        .await
        .unwrap()
        .rows_affected();
    assert_eq!(touched, 0);
}

#[tokio::test]
async fn the_events_tables_hold_their_own_rules() {
    let server = TempPostgres::start().await.expect("a private PostgreSQL");
    a_registration_is_for_exactly_one_existing_person(&server).await;
    a_person_holds_one_place_per_event_whichever_way_they_are_found(&server).await;
    only_someone_who_holds_a_place_can_be_marked_present(&server).await;
    an_event_keeps_its_days_its_status_and_its_closing_day_in_order(&server).await;
    two_live_clubs_cannot_share_a_name_but_an_archived_one_frees_it(&server).await;
    removing_an_event_or_a_person_removes_only_what_hangs_on_them(&server).await;
    one_institution_never_sees_or_writes_another_institutions_rows(&server).await;
}
