//! A worker, its database and doubles for the mail provider and the bucket.

#![allow(dead_code, unreachable_pub, clippy::unwrap_used, clippy::expect_used)]

use std::{
    collections::VecDeque,
    fmt::Write as _,
    sync::{Arc, Mutex},
    time::Duration,
};

use integration::mail::{MailError, Mailer, Message, SendFuture, Sent};
use jobs::{Settings, Worker};
use observability::Secret;
use persistence::testing::TempPostgres;
use serde_json::Value;
use sqlx::PgPool;
use tracing::{
    Event, Metadata, Subscriber,
    field::{Field, Visit},
    span,
};
use uuid::Uuid;
use worker::{
    consumers::{self, Deps},
    metrics::Metrics,
    storage::{DeleteError, DeleteFuture, ObjectDeleter},
};

pub const WEB: &str = "https://app.example.test";
pub const SEAL: &str = "0123456789abcdef0123456789abcdef";

/// How the provider behaves.
#[derive(Default)]
struct Behaviour {
    /// Every send fails with this.
    down: Option<MailError>,
    /// Sends to these addresses fail with this.
    refuses: Vec<(String, MailError)>,
    /// The first sends that succeed before the provider goes down.
    allow: Option<usize>,
}

/// A mail provider that remembers what it was given.
#[derive(Default)]
pub struct Postman {
    sent: Mutex<Vec<Message>>,
    behaviour: Mutex<Behaviour>,
}

impl Postman {
    pub fn down(&self, error: MailError) {
        self.behaviour.lock().unwrap().down = Some(error);
    }
    pub fn refuse(&self, address: &str, error: MailError) {
        self.behaviour
            .lock()
            .unwrap()
            .refuses
            .push((address.to_owned(), error));
    }
    pub fn go_down_after(&self, sends: usize, error: MailError) {
        let mut behaviour = self.behaviour.lock().unwrap();
        behaviour.allow = Some(sends);
        behaviour.down = Some(error);
    }
    pub fn heal(&self) {
        *self.behaviour.lock().unwrap() = Behaviour::default();
    }
    pub fn messages(&self) -> Vec<Message> {
        self.sent.lock().unwrap().clone()
    }
    pub fn count(&self) -> usize {
        self.sent.lock().unwrap().len()
    }
    pub fn addresses(&self) -> Vec<String> {
        let mut to: Vec<String> = self.messages().into_iter().map(|m| m.to).collect();
        to.sort();
        to
    }
    pub fn to(&self, address: &str) -> Vec<Message> {
        self.messages()
            .into_iter()
            .filter(|m| m.to == address)
            .collect()
    }
}

impl Mailer for Postman {
    fn send<'a>(&'a self, message: &'a Message) -> SendFuture<'a> {
        let verdict = {
            let mut guard = self.behaviour.lock().unwrap();
            let behaviour = &mut *guard;
            let refused = behaviour
                .refuses
                .iter()
                .find(|(to, _)| *to == message.to)
                .map(|(_, error)| error.clone());
            if let (Some(0) | None, Some(error)) = (behaviour.allow, &behaviour.down) {
                Err(error.clone())
            } else {
                if let Some(left) = behaviour.allow.as_mut() {
                    *left = left.saturating_sub(1);
                }
                refused.map_or(Ok(()), Err)
            }
        };
        let answer = verdict.map(|()| {
            let mut sent = self.sent.lock().unwrap();
            sent.push(message.clone());
            Sent {
                id: format!("test-{}", sent.len()),
                driver: "test",
            }
        });
        Box::pin(std::future::ready(answer))
    }
}

/// A bucket that remembers what it was asked to delete.
#[derive(Default)]
pub struct Bucket {
    pub deleted: Mutex<Vec<String>>,
    pub failures: Mutex<VecDeque<DeleteError>>,
}

impl ObjectDeleter for Bucket {
    fn delete<'a>(&'a self, keys: &'a [String]) -> DeleteFuture<'a> {
        let failure = self.failures.lock().unwrap().pop_front();
        if failure.is_none() {
            self.deleted.lock().unwrap().extend(keys.iter().cloned());
        }
        Box::pin(std::future::ready(failure.map_or(Ok(()), Err)))
    }
}

pub struct Row {
    pub delivered: bool,
    pub dead: bool,
    pub attempts: i32,
    pub error: Option<String>,
    pub payload: Value,
    pub waiting_for_a_retry: bool,
}

pub struct World {
    pub pool: PgPool,
    pub deps: Arc<Deps>,
    pub post: Arc<Postman>,
    pub bucket: Arc<Bucket>,
    pub metrics: Arc<Metrics>,
    pub max_attempts: i32,
}

impl World {
    /// A fresh database with the institution `w-a` ("Maple", a school) and its founder.
    pub async fn new(server: &TempPostgres, max_attempts: i32) -> Self {
        Self::build(server, max_attempts, None, None).await
    }

    /// The same with a mailer and a bucket of the test's choosing.
    pub async fn build(
        server: &TempPostgres,
        max_attempts: i32,
        mailer: Option<Arc<dyn Mailer>>,
        objects: Option<Arc<dyn ObjectDeleter>>,
    ) -> Self {
        let db = server.fresh_database().await.unwrap();
        let pool = server.owner_pool(&db).await.unwrap();
        let post = Arc::new(Postman::default());
        let bucket = Arc::new(Bucket::default());
        let metrics = Arc::new(Metrics::new());
        let deps = Arc::new(Deps {
            pool: pool.clone(),
            mailer: mailer.unwrap_or_else(|| post.clone()),
            objects: objects.unwrap_or_else(|| bucket.clone()),
            web_url: WEB.to_owned(),
            seal_secret: Secret::new(SEAL.to_owned()),
            max_attempts,
            metrics: metrics.clone(),
            year: || 2026,
        });
        let world = Self {
            pool,
            deps,
            post,
            bucket,
            metrics,
            max_attempts,
        };
        world.workspace("w-a", "Maple", "school").await;
        world
    }

    pub async fn exec(&self, sql: &str) {
        sqlx::query(sqlx::AssertSqlSafe(sql.to_owned()))
            .execute(&self.pool)
            .await
            .unwrap();
    }

    pub async fn count(&self, sql: &str) -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned()))
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    pub async fn user(&self, id: &str, email: &str) {
        sqlx::query(
            "insert into \"user\" (id, name, email) values ($1, $2, $3) on conflict do nothing",
        )
        .bind(id)
        .bind(format!("Name of {id}"))
        .bind(email)
        .execute(&self.pool)
        .await
        .unwrap();
    }

    pub async fn workspace(&self, id: &str, name: &str, kind: &str) {
        self.user(
            &format!("founder-{id}"),
            &format!("founder-{id}@example.test"),
        )
        .await;
        sqlx::query("insert into workspace (id, user_id, name, type, absence_alerts) values ($1, $2, $3, $4, true)")
            .bind(id)
            .bind(format!("founder-{id}"))
            .bind(name)
            .bind(kind)
            .execute(&self.pool)
            .await
            .unwrap();
    }

    /// A member with a login at `email`.
    pub async fn member(&self, workspace: &str, id: &str, email: &str, role: &str) {
        self.user(&format!("u-{id}"), email).await;
        sqlx::query("insert into workspace_member (id, workspace_id, user_id, role) values ($1, $2, $3, $4)")
            .bind(id)
            .bind(workspace)
            .bind(format!("u-{id}"))
            .bind(role)
            .execute(&self.pool)
            .await
            .unwrap();
    }

    pub async fn student(&self, workspace: &str, id: &str, first: &str, last: &str) {
        sqlx::query(
            "insert into student (id, workspace_id, first_name, last_name) values ($1, $2, $3, $4)",
        )
        .bind(id)
        .bind(workspace)
        .bind(first)
        .bind(last)
        .execute(&self.pool)
        .await
        .unwrap();
    }

    pub async fn guardian(&self, student: &str, email: &str) {
        sqlx::query("insert into guardian (id, student_id, name, email) values ($1, $2, 'G', $3)")
            .bind(Uuid::new_v4().to_string())
            .bind(student)
            .bind(email)
            .execute(&self.pool)
            .await
            .unwrap();
    }

    /// Writes an announcement as the API does.
    pub async fn announce(&self, workspace: &str, topic: &str, payload: &Value) -> Uuid {
        sqlx::query_scalar(
            "insert into outbox_event (workspace_id, topic, aggregate_type, aggregate_id, payload)
             values ($1, $2, 'thing', 'x', $3) returning id",
        )
        .bind(workspace)
        .bind(topic)
        .bind(payload)
        .fetch_one(&self.pool)
        .await
        .unwrap()
    }

    pub fn worker(&self) -> Worker {
        let mut settings = Settings::new("test-worker");
        settings.lease = Duration::from_secs(20);
        settings.max_attempts = self.max_attempts;
        // Tests force readiness through `run()`; a wide window keeps `available_at > now()` true
        // when the row is inspected after the worker returns under load.
        settings.backoff_base = Duration::from_secs(5);
        settings.backoff_cap = Duration::from_secs(10);
        Worker::new(self.pool.clone(), consumers::all(&self.deps), settings)
    }

    /// Lets events that wait for a retry run now, then leases and runs what is ready.
    pub async fn run(&self) -> usize {
        self.exec("update outbox_event set available_at = now() - interval '1 second' where delivered_at is null and dead_at is null")
            .await;
        self.worker().run_once().await.unwrap()
    }

    /// Puts a finished event back, as if the worker had died before it acknowledged.
    pub async fn replay(&self, id: Uuid) {
        sqlx::query("update outbox_event set delivered_at = null, dead_at = null, leased_by = null, lease_expires_at = null, available_at = now() where id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .unwrap();
    }

    /// An operator fixes the provider and sends a set-aside event again.
    pub async fn heal_and_redrive(&self, id: Uuid) {
        self.post.heal();
        sqlx::query("update outbox_event set dead_at = null, attempts = 0, last_error = null, available_at = now() where id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .unwrap();
        self.run().await;
    }

    pub async fn row(&self, id: Uuid) -> Row {
        let (delivered, dead, attempts, error, payload, waiting): (bool, bool, i32, Option<String>, Value, bool) =
            sqlx::query_as(
                "select delivered_at is not null, dead_at is not null, attempts, last_error, payload, available_at > now()
                   from outbox_event where id = $1",
            )
            .bind(id)
            .fetch_one(&self.pool)
            .await
            .unwrap();
        Row {
            delivered,
            dead,
            attempts,
            error,
            payload,
            waiting_for_a_retry: waiting,
        }
    }
}

/// Everything the process logged, as text.
#[derive(Default)]
pub struct Logs(Mutex<String>);

impl Logs {
    pub fn text(&self) -> String {
        self.0.lock().unwrap().clone()
    }
}

struct Writer<'a>(&'a mut String);

impl Visit for Writer<'_> {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        let _ = write!(self.0, "{}={value:?} ", field.name());
    }
}

struct Capture(Arc<Logs>);

impl Subscriber for Capture {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }
    fn new_span(&self, _: &span::Attributes<'_>) -> span::Id {
        span::Id::from_u64(1)
    }
    fn record(&self, _: &span::Id, _: &span::Record<'_>) {}
    fn record_follows_from(&self, _: &span::Id, _: &span::Id) {}
    fn event(&self, event: &Event<'_>) {
        let mut line = String::new();
        event.record(&mut Writer(&mut line));
        if let Ok(mut all) = self.0.0.lock() {
            all.push_str(&line);
            all.push('\n');
        }
    }
    fn enter(&self, _: &span::Id) {}
    fn exit(&self, _: &span::Id) {}
}

/// Starts capturing everything logged in this process. Call once per test binary.
pub fn capture_logs() -> Arc<Logs> {
    let logs = Arc::new(Logs::default());
    tracing::subscriber::set_global_default(Capture(logs.clone())).unwrap();
    logs
}
