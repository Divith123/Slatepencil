//! Shared setup for the API's database-backed tests: a private PostgreSQL, synthetic institutions,
//! sessions signed the way the sign-in library signs them, and a way to call the router without a
//! socket.

#![allow(
    unreachable_pub,
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use api::{app::app, state::AppState};
use authz::cookie::{cookie_name, sign_token};
use axum::{Router, body::Body};
use http::{HeaderMap, Request, StatusCode};
use http_body_util::BodyExt;
use persistence::testing::TempPostgres;
use serde_json::Value;
use sqlx::{PgPool, postgres::PgPoolOptions};
use tower::ServiceExt;

pub const SECRET: &str = "synthetic-test-secret-0123456789abcdef";

/// One database with the API in front of it. `owner` sees everything; `router` is the API running
/// as the unprivileged role, so row-level security applies to it.
pub struct World {
    pub owner: PgPool,
    pub app_pool: PgPool,
    pub router: Router,
}

impl World {
    pub async fn new(server: &TempPostgres) -> Self {
        let name = server.fresh_database().await.unwrap();
        let owner = server.owner_pool(&name).await.unwrap();
        let app_pool = PgPoolOptions::new()
            .max_connections(12)
            .connect(&server.app_url(&name))
            .await
            .unwrap();
        let router = app(AppState::new(app_pool.clone(), SECRET, false));
        Self {
            owner,
            app_pool,
            router,
        }
    }

    /// The same database, but the API connects as the table owner, which row-level security does not
    /// bind. Whatever isolation holds here is the application's own.
    pub fn without_rls(&self) -> Self {
        Self {
            owner: self.owner.clone(),
            app_pool: self.owner.clone(),
            router: app(AppState::new(self.owner.clone(), SECRET, false)),
        }
    }

    /// The API with its database pool already closed, as when the database is down.
    pub fn with_closed_pool(&self) -> Self {
        let pool = PgPoolOptions::new()
            .max_connections(1)
            .connect_lazy_with(self.app_pool.connect_options().as_ref().clone());
        let state = AppState::new(pool.clone(), SECRET, false);
        let closed = pool.clone();
        tokio::spawn(async move { closed.close().await });
        Self {
            owner: self.owner.clone(),
            app_pool: pool,
            router: app(state),
        }
    }

    /// A user with a live session. Returns `(user_id, cookie header)`.
    pub async fn person(&self, label: &str) -> (String, String) {
        let user = format!("u-{label}");
        sqlx::query("insert into \"user\" (id, name, email) values ($1, $2, $3)")
            .bind(&user)
            .bind(format!("Person {label}"))
            .bind(format!("{user}@example.test"))
            .execute(&self.owner)
            .await
            .unwrap();
        let token = format!("token-{label}-0123456789abcdef");
        sqlx::query(
            "insert into session (id, expires_at, token, updated_at, user_id)
             values ($1, (now() at time zone 'utc') + interval '1 day', $2, now(), $3)",
        )
        .bind(format!("s-{label}"))
        .bind(&token)
        .bind(&user)
        .execute(&self.owner)
        .await
        .unwrap();
        (
            user,
            format!(
                "{}={}",
                cookie_name(false),
                sign_token(&token, SECRET).unwrap()
            ),
        )
    }

    pub async fn workspace(&self, id: &str, founder: &str) {
        sqlx::query("insert into workspace (id, user_id, name, currency, timezone) values ($1, $2, $3, 'USD', 'UTC')")
            .bind(id)
            .bind(founder)
            .bind(format!("Synthetic {id}"))
            .execute(&self.owner)
            .await
            .unwrap();
    }

    pub async fn member(&self, workspace: &str, user: &str, role: &str) -> String {
        let id = format!("m-{workspace}-{user}");
        sqlx::query("insert into workspace_member (id, workspace_id, user_id, role) values ($1, $2, $3, $4)")
            .bind(&id)
            .bind(workspace)
            .bind(user)
            .bind(role)
            .execute(&self.owner)
            .await
            .unwrap();
        id
    }

    /// A student with a class; returns the student's id (a UUID, as the API requires).
    pub async fn student(&self, workspace: &str, n: u32) -> String {
        let id = format!("00000000-0000-4000-8000-{n:012}");
        let class = format!("class-{workspace}");
        sqlx::query("insert into school_class (id, workspace_id, name) values ($1, $2, 'Class 5') on conflict do nothing")
            .bind(&class)
            .bind(workspace)
            .execute(&self.owner)
            .await
            .unwrap();
        sqlx::query("insert into student (id, workspace_id, first_name, last_name, admission_number, class_id) values ($1, $2, 'Asha', $3, $4, $5)")
            .bind(&id)
            .bind(workspace)
            .bind(format!("Student{n}"))
            .bind(format!("A-{n}"))
            .bind(&class)
            .execute(&self.owner)
            .await
            .unwrap();
        id
    }

    /// A charge of `amount` due on `due`; returns its id.
    pub async fn charge(
        &self,
        workspace: &str,
        student: &str,
        n: u32,
        name: &str,
        amount: i64,
        due: &str,
    ) -> String {
        let id = format!("00000000-0000-4000-9000-{n:012}");
        sqlx::query("insert into fee_charge (id, workspace_id, student_id, name, amount, due_date) values ($1, $2, $3, $4, $5, $6::date)")
            .bind(&id)
            .bind(workspace)
            .bind(student)
            .bind(name)
            .bind(amount)
            .bind(due)
            .execute(&self.owner)
            .await
            .unwrap();
        id
    }

    /// A person with a live session who works in `workspace` as `role`. Returns `(member id, cookie)`.
    pub async fn staff_member(&self, workspace: &str, label: &str, role: &str) -> (String, String) {
        let (user, cookie) = self.person(label).await;
        let member = self.member(workspace, &user, role).await;
        (member, cookie)
    }

    pub async fn count(&self, sql: &str) -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!("select ({sql})::bigint")))
            .fetch_one(&self.owner)
            .await
            .unwrap()
    }

    pub async fn call(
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
        let body = body.map_or_else(Body::empty, |b| Body::from(serde_json::to_vec(b).unwrap()));
        let request = if method == "POST" {
            request.header("content-type", "application/json")
        } else {
            request
        };
        let response = self
            .router
            .clone()
            .oneshot(request.body(body).unwrap())
            .await
            .unwrap();
        let (parts, body) = response.into_parts();
        let bytes = body.collect().await.unwrap().to_bytes();
        let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        Reply {
            status: parts.status,
            headers: parts.headers,
            body: json,
        }
    }

    pub async fn post(&self, path: &str, cookie: &str, body: &Value) -> Reply {
        self.call("POST", path, Some(cookie), &[], Some(body)).await
    }

    pub async fn patch(&self, path: &str, cookie: &str, body: &Value) -> Reply {
        let mut request = Request::builder()
            .method("PATCH")
            .uri(path)
            .header("cookie", cookie)
            .header("content-type", "application/json");
        request = request.header("x-forwarded-for", "127.0.0.1");
        let response = self
            .router
            .clone()
            .oneshot(
                request
                    .body(Body::from(serde_json::to_vec(body).unwrap()))
                    .unwrap(),
            )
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

    pub async fn delete(&self, path: &str, cookie: &str) -> Reply {
        self.call("DELETE", path, Some(cookie), &[], None).await
    }

    pub async fn get(&self, path: &str, cookie: &str) -> Reply {
        self.call("GET", path, Some(cookie), &[], None).await
    }
}

pub struct Reply {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Value,
}

impl Reply {
    pub fn code(&self) -> &str {
        self.body["code"].as_str().unwrap_or("")
    }
}

/// Runs `n` futures at once on the current runtime and returns their results (completion order).
pub async fn join_all<F, Fut, T>(n: usize, make: F) -> Vec<T>
where
    F: Fn(usize) -> Fut,
    Fut: std::future::Future<Output = T>,
{
    use std::{future::Future, pin::Pin, task::Poll};
    let mut pending: Vec<Pin<Box<dyn Future<Output = T> + '_>>> =
        (0..n).map(|i| Box::pin(make(i)) as _).collect();
    let mut out = Vec::new();
    while !pending.is_empty() {
        let done = std::future::poll_fn(|cx| {
            for i in 0..pending.len() {
                if let Poll::Ready(value) = pending[i].as_mut().poll(cx) {
                    drop(pending.swap_remove(i));
                    return Poll::Ready(value);
                }
            }
            Poll::Pending
        })
        .await;
        out.push(done);
    }
    out
}
