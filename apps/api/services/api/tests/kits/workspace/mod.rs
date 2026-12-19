//! Shared setup for the workspace, profile and onboarding tests: the router with an in-memory
//! object store installed, the row-level security parts the routes touch applied as an operator
//! would apply them, and people who belong to institutions through members with real UUIDs.

#![allow(
    unreachable_pub,
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use std::sync::Arc;

use api::storage::{MemoryStore, Objects};
use axum::{Extension, Router, body::Body};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use persistence::testing::TempPostgres;
use serde_json::Value;
use tower::ServiceExt;
use uuid::Uuid;

use super::support::{Reply, World};

/// The row-level security parts these routes touch.
pub const RLS: [&str; 3] = [
    include_str!("../../../../../crates/persistence/rls/parts/platform/bulk.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/people/staff.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/people/workspace.sql"),
];

/// Two institutions' worth of ids.
pub const A: &str = "00000000-0000-4000-8000-0000000000a1";
pub const B: &str = "00000000-0000-4000-8000-0000000000b2";

pub struct Kit {
    pub world: World,
    pub store: Arc<MemoryStore>,
    router: Router,
}

/// A person with a live session.
#[derive(Clone)]
pub struct Person {
    pub user: String,
    pub cookie: String,
    pub email: String,
    /// The membership in the institution they were made a member of (empty for nobody).
    pub member: String,
}

impl Kit {
    pub async fn new(server: &TempPostgres) -> Self {
        let world = World::new(server).await;
        for part in RLS {
            sqlx::raw_sql(part).execute(&world.owner).await.unwrap();
        }
        let store = Arc::new(MemoryStore::default());
        let router = world
            .router
            .clone()
            .layer(Extension(Objects::new(store.clone())));
        Self {
            world,
            store,
            router,
        }
    }

    /// The same database, API and store, with the API connecting as the table owner, which
    /// row-level security does not bind: what holds here is the application's own isolation.
    pub fn without_rls(&self) -> Self {
        let world = self.world.without_rls();
        let router = world
            .router
            .clone()
            .layer(Extension(Objects::new(self.store.clone())));
        Self {
            world,
            store: self.store.clone(),
            router,
        }
    }

    /// The API with no object store installed, as on an installation without a bucket.
    pub fn without_store(&self) -> Self {
        Self {
            world: World {
                owner: self.world.owner.clone(),
                app_pool: self.world.app_pool.clone(),
                router: self.world.router.clone(),
            },
            store: self.store.clone(),
            router: self.world.router.clone(),
        }
    }

    /// Sends a request; a JSON body is sent as `application/json` whatever the method.
    pub async fn send(
        &self,
        method: &str,
        path: &str,
        cookie: Option<&str>,
        headers: &[(&str, &str)],
        body: Option<&Value>,
    ) -> Reply {
        let mut request = Request::builder().method(method).uri(path);
        if let Some(cookie) = cookie {
            request = request.header("cookie", cookie);
        }
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        if body.is_some() {
            request = request.header("content-type", "application/json");
        }
        let body = body.map_or_else(Body::empty, |b| Body::from(serde_json::to_vec(b).unwrap()));
        let response = self
            .router
            .clone()
            .oneshot(request.body(body).unwrap())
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

    pub async fn get(&self, path: &str, who: &Person) -> Reply {
        self.send("GET", path, Some(&who.cookie), &[], None).await
    }

    pub async fn delete(&self, path: &str, who: &Person) -> Reply {
        self.send("DELETE", path, Some(&who.cookie), &[], None)
            .await
    }

    pub async fn post(&self, path: &str, who: &Person, body: &Value) -> Reply {
        self.send("POST", path, Some(&who.cookie), &[], Some(body))
            .await
    }

    pub async fn patch(&self, path: &str, who: &Person, body: &Value) -> Reply {
        self.send("PATCH", path, Some(&who.cookie), &[], Some(body))
            .await
    }

    pub async fn put(&self, path: &str, who: &Person, body: &Value) -> Reply {
        self.send("PUT", path, Some(&who.cookie), &[], Some(body))
            .await
    }

    /// A request nobody signed.
    pub async fn anonymous(&self, method: &str, path: &str, body: Option<&Value>) -> Reply {
        self.send(method, path, None, &[], body).await
    }

    /// A new person with a live session who belongs to nothing yet.
    pub async fn newcomer(&self, label: &str) -> Person {
        let (user, cookie) = self.world.person(label).await;
        Person {
            email: format!("{user}@example.test"),
            user,
            cookie,
            member: String::new(),
        }
    }

    /// A member row with a real UUID, made `last_active_at` the latest so it is the institution
    /// the person works in.
    pub async fn enrol(&self, workspace: &str, user: &str, role: &str) -> String {
        let id = Uuid::new_v4().to_string();
        sqlx::query(
            "insert into workspace_member (id, workspace_id, user_id, role, last_active_at, created_at)
             values ($1, $2, $3, $4, now() at time zone 'utc', now() at time zone 'utc')",
        )
        .bind(&id)
        .bind(workspace)
        .bind(user)
        .bind(role)
        .execute(&self.world.owner)
        .await
        .unwrap();
        id
    }

    /// A new person who is a member of `workspace` as `role`.
    pub async fn member(&self, workspace: &str, label: &str, role: &str) -> Person {
        let mut person = self.newcomer(label).await;
        person.member = self.enrol(workspace, &person.user, role).await;
        person
    }

    /// An institution with a founder who owns it.
    pub async fn institution(&self, id: &str, label: &str) -> Person {
        let owner = self.newcomer(label).await;
        self.world.workspace(id, &owner.user).await;
        let member = self.enrol(id, &owner.user, "owner").await;
        Person { member, ..owner }
    }

    /// A student (with a class) in `workspace`, to show what goes when an institution does.
    pub async fn student_in(&self, workspace: &str) -> String {
        self.world
            .student(workspace, if workspace == A { 1 } else { 2 })
            .await
    }

    pub async fn count(&self, sql: &str) -> i64 {
        self.world.count(sql).await
    }

    pub async fn text(&self, sql: &str) -> String {
        sqlx::query_scalar::<_, Option<String>>(sqlx::AssertSqlSafe(sql.to_owned()))
            .fetch_one(&self.world.owner)
            .await
            .unwrap()
            .unwrap_or_default()
    }

    /// The security log of an institution, oldest first: `(kind, summary, actor name)`.
    pub async fn log(&self, workspace: &str) -> Vec<(String, String, String)> {
        sqlx::query_as(
            "select kind, summary, actor_name from security_event
              where workspace_id = $1 order by created_at, id",
        )
        .bind(workspace)
        .fetch_all(&self.world.owner)
        .await
        .unwrap()
    }
}

pub fn ok(reply: &Reply) -> bool {
    reply.status == StatusCode::OK
}
