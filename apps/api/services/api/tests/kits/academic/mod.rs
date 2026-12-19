//! Shared setup for the academic modules' HTTP tests (timetable, attendance, homework, curriculum):
//! calls with a body on any method, the row-level-security policies of these modules, ids in the
//! form the API checks, and the rows the scenarios stand on.

#![allow(
    unreachable_pub,
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use axum::body::Body;
use http::Request;
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

use crate::support::{Reply, World};

pub const A: &str = "w-aaaaaaaa";
pub const B: &str = "w-bbbbbbbb";

/// Any method, with a JSON body when there is one.
pub async fn send(
    w: &World,
    method: &str,
    path: &str,
    cookie: &str,
    body: Option<&Value>,
) -> Reply {
    let mut request = Request::builder()
        .method(method)
        .uri(path)
        .header("cookie", cookie);
    let payload = match body {
        Some(b) => {
            request = request.header("content-type", "application/json");
            Body::from(serde_json::to_vec(b).unwrap())
        }
        None => Body::empty(),
    };
    let response = w
        .router
        .clone()
        .oneshot(request.body(payload).unwrap())
        .await
        .unwrap();
    let (parts, body) = response.into_parts();
    let bytes = body.collect().await.unwrap().to_bytes();
    Reply {
        status: parts.status,
        headers: parts.headers,
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    }
}

pub async fn put(w: &World, path: &str, cookie: &str, body: &Value) -> Reply {
    send(w, "PUT", path, cookie, Some(body)).await
}

/// Switches on row-level security for the tables of these modules, as the operator will.
pub async fn rls(w: &World) {
    for sql in [
        include_str!("../../../../../crates/persistence/rls/parts/academic/timetable.sql"),
        include_str!("../../../../../crates/persistence/rls/parts/academic/attendance.sql"),
        include_str!("../../../../../crates/persistence/rls/parts/academic/homework.sql"),
        include_str!("../../../../../crates/persistence/rls/parts/academic/curriculum.sql"),
    ] {
        sqlx::raw_sql(sql).execute(&w.owner).await.unwrap();
    }
}

/// An id the API accepts as a record id.
pub fn uid(n: u32) -> String {
    format!("00000000-0000-4000-a000-{n:012}")
}

pub async fn text(w: &World, sql: &str) -> String {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("select ({sql})::text")))
        .fetch_one(&w.owner)
        .await
        .unwrap()
}

/// The date `n` days from today at the institutions of these tests (UTC).
pub async fn day(w: &World, n: i32) -> String {
    text(w, &format!("(now() at time zone 'UTC')::date + {n}")).await
}

/// The first date from tomorrow on that falls on `weekday` (`mon` … `sun`).
pub async fn next(w: &World, weekday: &str) -> String {
    let isodow = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"]
        .iter()
        .position(|d| *d == weekday)
        .unwrap()
        + 1;
    for n in 1..=7 {
        let date = day(w, n).await;
        let got = text(w, &format!("extract(isodow from '{date}'::date)")).await;
        if got == isodow.to_string() {
            return date;
        }
    }
    unreachable!()
}

pub async fn class(w: &World, ws: &str, n: u32, name: &str, position: i32) -> String {
    let id = uid(1000 + n);
    sqlx::query(
        "insert into school_class (id, workspace_id, name, position) values ($1, $2, $3, $4)",
    )
    .bind(&id)
    .bind(ws)
    .bind(name)
    .bind(position)
    .execute(&w.owner)
    .await
    .unwrap();
    id
}

pub async fn section(w: &World, class: &str, n: u32, name: &str) -> String {
    let id = uid(2000 + n);
    sqlx::query("insert into class_section (id, class_id, name) values ($1, $2, $3)")
        .bind(&id)
        .bind(class)
        .bind(name)
        .execute(&w.owner)
        .await
        .unwrap();
    id
}

pub async fn learner(
    w: &World,
    ws: &str,
    n: u32,
    first: &str,
    class: &str,
    section: Option<&str>,
) -> String {
    let id = uid(3000 + n);
    sqlx::query(
        "insert into student (id, workspace_id, first_name, last_name, admission_number, class_id, section_id)
         values ($1, $2, $3, 'Rao', $4, $5, $6)",
    )
    .bind(&id)
    .bind(ws)
    .bind(first)
    .bind(format!("A-{n}"))
    .bind(class)
    .bind(section)
    .execute(&w.owner)
    .await
    .unwrap();
    id
}

pub async fn subject(w: &World, ws: &str, n: u32, name: &str) -> String {
    let id = uid(4000 + n);
    sqlx::query("insert into subject (id, workspace_id, name, code) values ($1, $2, $3, '')")
        .bind(&id)
        .bind(ws)
        .bind(name)
        .execute(&w.owner)
        .await
        .unwrap();
    id
}

pub async fn period(
    w: &World,
    ws: &str,
    n: u32,
    name: &str,
    start: &str,
    end: &str,
    is_break: bool,
) -> String {
    let id = uid(5000 + n);
    sqlx::query("insert into period (id, workspace_id, name, start_time, end_time, is_break) values ($1, $2, $3, $4, $5, $6)")
        .bind(&id)
        .bind(ws)
        .bind(name)
        .bind(start)
        .bind(end)
        .bind(is_break)
        .execute(&w.owner)
        .await
        .unwrap();
    id
}

/// A lesson in the weekly timetable, put there directly.
pub async fn lesson(
    w: &World,
    ws: &str,
    n: u32,
    (class, section): (&str, Option<&str>),
    (day, period, subject): (&str, &str, &str),
    teacher: Option<&str>,
    room: &str,
) -> String {
    let id = uid(6000 + n);
    sqlx::query(
        "insert into timetable_entry (id, workspace_id, class_id, section_id, day, period_id, subject_id, teacher_id, room)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(&id)
    .bind(ws)
    .bind(class)
    .bind(section)
    .bind(day)
    .bind(period)
    .bind(subject)
    .bind(teacher)
    .bind(room)
    .execute(&w.owner)
    .await
    .unwrap();
    id
}

/// A trigger that refuses every insert into `table`, to prove a request is all or nothing.
pub async fn refuse_inserts(w: &World, table: &str) {
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "create or replace function refuse_{table}() returns trigger language plpgsql as $$ begin raise exception 'forced'; end $$;
         create trigger refuse_{table} before insert on {table} for each row execute function refuse_{table}();"
    )))
    .execute(&w.owner)
    .await
    .unwrap();
}

pub async fn allow_inserts(w: &World, table: &str) {
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "drop trigger refuse_{table} on {table};"
    )))
    .execute(&w.owner)
    .await
    .unwrap();
}

/// A member of staff whose membership id has the form the API checks. Returns `(member id, cookie)`.
pub async fn member(w: &World, ws: &str, label: &str, role: &str, n: u32) -> (String, String) {
    let (user, cookie) = w.person(label).await;
    let id = uid(7000 + n);
    sqlx::query(
        "insert into workspace_member (id, workspace_id, user_id, role) values ($1, $2, $3, $4)",
    )
    .bind(&id)
    .bind(ws)
    .bind(&user)
    .bind(role)
    .execute(&w.owner)
    .await
    .unwrap();
    (id, cookie)
}
