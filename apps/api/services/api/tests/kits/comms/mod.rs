//! One school for the notices, messages, portal and certificates tests: staff of every kind that
//! matters, parents with and without an account, two classes, and a second institution.

#![allow(
    dead_code,
    unreachable_pub,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use axum::body::Body;
use http::Request;
use http_body_util::BodyExt;
use persistence::testing::TempPostgres;
use serde_json::Value;
use tower::ServiceExt;

use crate::support::{Reply, World};

pub const A: &str = "w-aaaaaaaa";
pub const B: &str = "w-bbbbbbbb";

/// Every row-level security part the four modules and the reads they share touch.
const PARTS: [&str; 12] = [
    include_str!("../../../../../crates/persistence/rls/parts/people/admissions.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/academic/attendance.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/platform/bulk.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/people/certificates.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/academic/exams.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/comms/messages.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/comms/notices.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/academic/report_cards.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/academic/rollover.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/people/staff.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/academic/timetable.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/people/workspace.sql"),
];

/// A person with a live session.
pub struct Person {
    pub cookie: String,
    pub member: String,
    pub user: String,
}

pub struct Fx {
    pub world: World,
    pub owner: Person,
    pub admin: Person,
    /// A teacher: may view and write notices and messages, nothing more.
    pub author: Person,
    pub other: Person,
    /// Views and writes messages, views notices.
    pub accountant: Person,
    /// Views and writes messages (all of them) and notices, prepares certificates.
    pub desk: Person,
    /// Only views notices.
    pub reader: Person,
    /// Holds no permission at all.
    pub gate: Person,
    pub mother: Person,
    pub father: Person,
    pub balas: Person,
    pub owner_b: Person,
    pub mother_b: Person,
    pub class_a: String,
    pub class_b: String,
    pub asha: String,
    pub bala: String,
    pub chitra: String,
}

pub fn uuid(kind: u32, n: u32) -> String {
    format!("00000000-0000-4000-{kind:04}-{n:012}")
}

async fn member(world: &World, workspace: &str, label: &str, role: &str) -> Person {
    let (member, cookie) = world.staff_member(workspace, label, role).await;
    if role == "guardian" {
        sqlx::query("update \"user\" set email_verified = true where id = $1")
            .bind(format!("u-{label}"))
            .execute(&world.owner)
            .await
            .unwrap();
    }
    Person {
        cookie,
        member,
        user: format!("u-{label}"),
    }
}

async fn class(world: &World, workspace: &str, id: &str, name: &str, position: i32) {
    sqlx::query(
        "insert into school_class (id, workspace_id, name, position) values ($1, $2, $3, $4)",
    )
    .bind(id)
    .bind(workspace)
    .bind(name)
    .bind(position)
    .execute(&world.owner)
    .await
    .unwrap();
}

async fn child(world: &World, workspace: &str, id: &str, first: &str, class: &str, email: &str) {
    sqlx::query("insert into student (id, workspace_id, first_name, last_name, class_id) values ($1, $2, $3, 'Rao', $4)")
        .bind(id)
        .bind(workspace)
        .bind(first)
        .bind(class)
        .execute(&world.owner)
        .await
        .unwrap();
    if !email.is_empty() {
        guardian(world, id, "Guardian", email).await;
    }
}

pub async fn guardian(world: &World, student: &str, name: &str, email: &str) -> String {
    let id = uuid::Uuid::new_v4().to_string();
    sqlx::query("insert into guardian (id, student_id, name, email) values ($1, $2, $3, $4)")
        .bind(&id)
        .bind(student)
        .bind(name)
        .bind(email)
        .execute(&world.owner)
        .await
        .unwrap();
    id
}

/// The school, built on a private database with every row-level security part applied.
pub async fn school(server: &TempPostgres) -> Fx {
    let world = World::new(server).await;
    for part in PARTS {
        sqlx::raw_sql(part).execute(&world.owner).await.unwrap();
    }
    let (founder_a, cookie_a) = world.person("founder-a").await;
    let (founder_b, cookie_b) = world.person("founder-b").await;
    world.workspace(A, &founder_a).await;
    world.workspace(B, &founder_b).await;
    let owner = Person {
        member: world.member(A, &founder_a, "owner").await,
        cookie: cookie_a,
        user: founder_a,
    };
    let owner_b = Person {
        member: world.member(B, &founder_b, "owner").await,
        cookie: cookie_b,
        user: founder_b,
    };
    let admin = member(&world, A, "admin", "admin").await;
    let author = member(&world, A, "author", "teacher").await;
    let other = member(&world, A, "other", "teacher").await;
    let accountant = member(&world, A, "accountant", "accountant").await;
    let desk = member(&world, A, "desk", "front-desk").await;
    let reader = member(&world, A, "reader", "staff").await;
    let gate = member(&world, A, "gate", "gate").await;
    let mother = member(&world, A, "mother", "guardian").await;
    let father = member(&world, A, "father", "guardian").await;
    let balas = member(&world, A, "balas", "guardian").await;
    let mother_b = member(&world, B, "mother-b", "guardian").await;
    let (class_a, class_b, class_x) = (uuid(1, 1), uuid(1, 2), uuid(1, 3));
    class(&world, A, &class_a, "Class A", 1).await;
    class(&world, A, &class_b, "Class B", 2).await;
    class(&world, B, &class_x, "Class X", 1).await;
    let (asha, bala, chitra) = (uuid(2, 1), uuid(2, 2), uuid(2, 3));
    child(&world, A, &asha, "Asha", &class_a, "u-mother@example.test").await;
    guardian(&world, &asha, "Father", "u-father@example.test").await;
    // The school holds an address for this guardian, who has no account in the portal.
    guardian(&world, &asha, "Aunt", "aunt@example.test").await;
    child(&world, A, &bala, "Bala", &class_b, "u-balas@example.test").await;
    child(
        &world,
        B,
        &chitra,
        "Chitra",
        &class_x,
        "u-mother-b@example.test",
    )
    .await;
    Fx {
        world,
        owner,
        admin,
        author,
        other,
        accountant,
        desk,
        reader,
        gate,
        mother,
        father,
        balas,
        owner_b,
        mother_b,
        class_a,
        class_b,
        asha,
        bala,
        chitra,
    }
}

/// A request with a JSON body and any method (the shared support only sends bodies on POST and PATCH).
pub async fn send(world: &World, method: &str, path: &str, cookie: &str, body: &Value) -> Reply {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header("cookie", cookie)
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(body).unwrap()))
        .unwrap();
    let response = world.router.clone().oneshot(request).await.unwrap();
    let (parts, body) = response.into_parts();
    let bytes = body.collect().await.unwrap().to_bytes();
    Reply {
        status: parts.status,
        headers: parts.headers,
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    }
}

/// Makes every insert into `table` take `seconds`, so requests overlap.
pub async fn slow_inserts(world: &World, table: &str, seconds: f64) {
    slow_writes_on(world, table, seconds, "insert").await;
}

/// Makes every insert into and update of `table` take `seconds`, so requests overlap.
pub async fn slow_writes(world: &World, table: &str, seconds: f64) {
    slow_writes_on(world, table, seconds, "insert or update").await;
}

async fn slow_writes_on(world: &World, table: &str, seconds: f64, events: &str) {
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "create or replace function slow_{table}() returns trigger language plpgsql as
         $$ begin perform pg_sleep({seconds}); return new; end $$;
         drop trigger if exists slow_{table} on {table};
         create trigger slow_{table} before {events} on {table} for each row execute function slow_{table}();"
    )))
    .execute(&world.owner)
    .await
    .unwrap();
}

/// Makes the next write to `table` fail, to see that everything else the request did is undone.
pub async fn fail_inserts(world: &World, table: &str) {
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "create or replace function fail_{table}() returns trigger language plpgsql as
         $$ begin raise exception 'forced failure on {table}'; end $$;
         drop trigger if exists fail_{table} on {table};
         create trigger fail_{table} before insert on {table} for each row execute function fail_{table}();"
    )))
    .execute(&world.owner)
    .await
    .unwrap();
}

/// Removes what [`slow_inserts`] and [`fail_inserts`] put on `table`.
pub async fn calm(world: &World, table: &str) {
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "drop trigger if exists slow_{table} on {table}; drop trigger if exists fail_{table} on {table};"
    )))
    .execute(&world.owner)
    .await
    .unwrap();
}
