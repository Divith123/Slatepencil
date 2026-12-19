//! Shared setup for the tests of the records, workspace, onboarding, profile, assistant, storage
//! and data-records routes: the router with an in-memory object store and a scripted assistant
//! installed, and a way to send any kind of body.

#![allow(
    unreachable_pub,
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use std::sync::Arc;

use api::{
    ai::{Assistant, ProviderError, Scripted},
    storage::{MemoryStore, Objects},
};
use axum::{Extension, Router, body::Body};
use http::{HeaderMap, Request, StatusCode};
use http_body_util::BodyExt;
use persistence::testing::TempPostgres;
use serde_json::Value;
use tower::ServiceExt;

use super::support::World;

/// The row-level security parts the routes under test touch, applied as the operator would.
pub const RLS: [&str; 5] = [
    include_str!("../../../../../crates/persistence/rls/parts/platform/bulk.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/people/staff.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/people/workspace.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/platform/data_records.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/finance/payroll.sql"),
];

/// What a call answered.
pub struct Raw {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub bytes: Vec<u8>,
}

impl Raw {
    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.bytes).unwrap_or(Value::Null)
    }

    pub fn code(&self) -> String {
        self.json()["code"].as_str().unwrap_or_default().to_owned()
    }

    pub fn detail(&self) -> String {
        self.json()["detail"]
            .as_str()
            .unwrap_or_default()
            .to_owned()
    }

    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.bytes).into_owned()
    }
}

pub struct Kit {
    pub world: World,
    pub store: Arc<MemoryStore>,
    pub provider: Arc<Scripted>,
    router: Router,
}

impl Kit {
    pub async fn new(server: &TempPostgres) -> Self {
        let world = World::new(server).await;
        for part in RLS {
            sqlx::raw_sql(part).execute(&world.owner).await.unwrap();
        }
        let store = Arc::new(MemoryStore::default());
        let provider = Arc::new(Scripted::new(
            "test-model",
            Ok("It is a **test** reply.".to_owned()),
        ));
        let router = world
            .router
            .clone()
            .layer(Extension(Objects::new(store.clone())))
            .layer(Extension(Assistant::new(provider.clone())));
        Self {
            world,
            store,
            provider,
            router,
        }
    }

    /// The same API with the provider answering `answer`.
    pub fn answering(&mut self, answer: Result<String, ProviderError>) {
        self.provider = Arc::new(Scripted::new("test-model", answer));
        self.router = self
            .world
            .router
            .clone()
            .layer(Extension(Objects::new(self.store.clone())))
            .layer(Extension(Assistant::new(self.provider.clone())));
    }

    /// The router as it is without a store or a provider installed.
    pub fn bare(&self) -> Router {
        self.world.router.clone()
    }

    pub async fn raw(
        &self,
        router: &Router,
        method: &str,
        path: &str,
        cookie: Option<&str>,
        headers: &[(&str, &str)],
        body: Vec<u8>,
    ) -> Raw {
        let mut request = Request::builder().method(method).uri(path);
        if let Some(cookie) = cookie {
            request = request.header("cookie", cookie);
        }
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let response = router
            .clone()
            .oneshot(request.body(Body::from(body)).unwrap())
            .await
            .unwrap();
        let (parts, body) = response.into_parts();
        Raw {
            status: parts.status,
            headers: parts.headers,
            bytes: body.collect().await.unwrap().to_bytes().to_vec(),
        }
    }

    /// A call with an optional JSON body, whatever the method.
    pub async fn call(&self, method: &str, path: &str, cookie: &str, body: Option<&Value>) -> Raw {
        self.call_as(Some(cookie), method, path, body).await
    }

    pub async fn call_as(
        &self,
        cookie: Option<&str>,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> Raw {
        let (headers, bytes): (Vec<(&str, &str)>, Vec<u8>) = match body {
            Some(b) => (
                vec![("content-type", "application/json")],
                serde_json::to_vec(b).unwrap(),
            ),
            None => (Vec::new(), Vec::new()),
        };
        self.raw(&self.router, method, path, cookie, &headers, bytes)
            .await
    }

    pub async fn get(&self, path: &str, cookie: &str) -> Raw {
        self.call("GET", path, cookie, None).await
    }

    pub async fn post(&self, path: &str, cookie: &str, body: &Value) -> Raw {
        self.call("POST", path, cookie, Some(body)).await
    }

    pub async fn patch(&self, path: &str, cookie: &str, body: &Value) -> Raw {
        self.call("PATCH", path, cookie, Some(body)).await
    }

    pub async fn delete(&self, path: &str, cookie: &str) -> Raw {
        self.call("DELETE", path, cookie, None).await
    }

    /// A file sent as the body of a request.
    pub async fn upload(&self, path: &str, cookie: &str, content_type: &str, bytes: &[u8]) -> Raw {
        self.raw(
            &self.router,
            "POST",
            path,
            Some(cookie),
            &[("content-type", content_type)],
            bytes.to_vec(),
        )
        .await
    }
}
