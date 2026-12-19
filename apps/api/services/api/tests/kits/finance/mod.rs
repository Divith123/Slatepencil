//! What the money, scholarship, accounting and rollover tests share: two institutions with the people
//! who work in them, a way to call `PUT`, and the row-level security policies of these modules, applied
//! exactly as the files in `crates/persistence/rls/parts` are written.

#![allow(
    unreachable_pub,
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[path = "../../support/mod.rs"]
pub mod support;

use axum::body::Body;
use http::Request;
use http_body_util::BodyExt;
use persistence::testing::TempPostgres;
use serde_json::Value;
use support::{Reply, World};
use tower::ServiceExt;

pub const A: &str = "w-aaaaaaaa";
pub const B: &str = "w-bbbbbbbb";

/// Two institutions. In A: an owner, two accountants, a teacher, a front-desk clerk, a parent. In B:
/// an owner.
pub struct Fx {
    pub world: World,
    pub owner: String,
    pub owner_member: String,
    pub accountant: String,
    pub accountant_member: String,
    pub second: String,
    pub second_member: String,
    pub teacher: String,
    pub front_desk: String,
    pub guardian: String,
    pub owner_b: String,
}

pub async fn fixture(server: &TempPostgres, parts: &[&str]) -> Fx {
    let world = World::new(server).await;
    for sql in parts {
        sqlx::raw_sql(sqlx::AssertSqlSafe((*sql).to_owned()))
            .execute(&world.owner)
            .await
            .unwrap();
    }
    let (founder_a, _) = world.person("founder-a").await;
    let (founder_b, owner_b) = world.person("founder-b").await;
    world.workspace(A, &founder_a).await;
    world.workspace(B, &founder_b).await;
    world.member(B, &founder_b, "owner").await;
    let (owner_member, owner) = world.staff_member(A, "owner", "owner").await;
    let (accountant_member, accountant) = world.staff_member(A, "accountant", "accountant").await;
    let (second_member, second) = world.staff_member(A, "second", "accountant").await;
    let (_, teacher) = world.staff_member(A, "teacher", "teacher").await;
    let (_, front_desk) = world.staff_member(A, "front-desk", "front-desk").await;
    let (_, guardian) = world.staff_member(A, "guardian", "guardian").await;
    Fx {
        world,
        owner,
        owner_member,
        accountant,
        accountant_member,
        second,
        second_member,
        teacher,
        front_desk,
        guardian,
        owner_b,
    }
}

/// `PUT` with a JSON body.
pub async fn put(world: &World, path: &str, cookie: &str, body: &Value) -> Reply {
    let request = Request::builder()
        .method("PUT")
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

/// A `POST` with extra headers (an `Idempotency-Key`).
pub async fn post_with(
    world: &World,
    path: &str,
    cookie: &str,
    headers: &[(&str, &str)],
    body: &Value,
) -> Reply {
    world
        .call("POST", path, Some(cookie), headers, Some(body))
        .await
}

/// A class named `name` in `workspace`, with `sections` sections; returns the class id and the
/// section ids.
pub async fn class(
    world: &World,
    workspace: &str,
    id: &str,
    name: &str,
    position: i32,
    sections: &[(&str, &str)],
) -> (String, Vec<String>) {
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
    for (section, section_name) in sections {
        sqlx::query("insert into class_section (id, class_id, name) values ($1, $2, $3)")
            .bind(section)
            .bind(id)
            .bind(section_name)
            .execute(&world.owner)
            .await
            .unwrap();
    }
    (
        id.to_owned(),
        sections.iter().map(|(s, _)| (*s).to_owned()).collect(),
    )
}

/// A student in `class` (and `section`), with a name and a status; the id is a UUID, as the API
/// requires.
pub async fn learner(
    world: &World,
    workspace: &str,
    n: u32,
    name: &str,
    class: Option<&str>,
    section: Option<&str>,
    status: &str,
) -> String {
    let id = format!("00000000-0000-4000-8000-{n:012}");
    sqlx::query(
        "insert into student (id, workspace_id, first_name, last_name, admission_number, class_id, section_id, status)
         values ($1, $2, $3, 'Rao', $4, $5, $6, $7)",
    )
    .bind(&id)
    .bind(workspace)
    .bind(name)
    .bind(format!("AD-{n}"))
    .bind(class)
    .bind(section)
    .bind(status)
    .execute(&world.owner)
    .await
    .unwrap();
    id
}

/// An academic year.
pub async fn year(
    world: &World,
    workspace: &str,
    id: &str,
    name: &str,
    start: &str,
    end: &str,
    status: &str,
) {
    sqlx::query(
        "insert into academic_year (id, workspace_id, name, start_date, end_date, status)
         values ($1, $2, $3, $4::date, $5::date, $6)",
    )
    .bind(id)
    .bind(workspace)
    .bind(name)
    .bind(start)
    .bind(end)
    .bind(status)
    .execute(&world.owner)
    .await
    .unwrap();
}

/// A trigger that raises when a row of `table` is written with `column = value`, so a request that
/// reaches that row fails after its earlier steps ran.
pub async fn fail_on(world: &World, table: &str, column: &str, value: &str) {
    let sql = format!(
        "create function boom_{table}() returns trigger language plpgsql as $$
           begin
             if new.{column} = '{value}' then raise exception 'forced failure'; end if;
             return new;
           end $$;
         create trigger boom before insert or update on {table}
           for each row execute function boom_{table}();"
    );
    sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
        .execute(&world.owner)
        .await
        .unwrap();
}

/// The ids of a list in a reply, by `key`.
pub fn ids(reply: &Reply, list: &str, key: &str) -> Vec<String> {
    reply.body[list]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row[key].as_str().unwrap_or_default().to_owned())
        .collect()
}

/// A `GET` whose answer is not JSON (a file): the status, the headers and the text.
pub async fn raw_get(
    world: &World,
    path: &str,
    cookie: &str,
) -> (http::StatusCode, http::HeaderMap, String) {
    let request = Request::builder()
        .method("GET")
        .uri(path)
        .header("cookie", cookie)
        .body(Body::empty())
        .unwrap();
    let response = world.router.clone().oneshot(request).await.unwrap();
    let (parts, body) = response.into_parts();
    let bytes = body.collect().await.unwrap().to_bytes();
    (
        parts.status,
        parts.headers,
        String::from_utf8(bytes.to_vec()).unwrap(),
    )
}
