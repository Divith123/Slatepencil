//! Shared setup for the tests of the records, assistant, storage, security, email, auth and
//! data-records routes: the real router with the row-level security of every table these routes
//! read applied (`enable.sql` comes with the test cluster; the parts are added here), an in-memory
//! object store and a scripted assistant installed, and a way to send any kind of body.

#![allow(
    unreachable_pub,
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines,
    clippy::similar_names
)]

use std::sync::Arc;

use api::{
    ai::{AiProvider, Assistant, ProviderError, Scripted},
    state::AppState,
    storage::{MemoryStore, Objects},
};
use axum::{Extension, Router, body::Body};
use http::{HeaderMap, Request, StatusCode};
use http_body_util::BodyExt;
use persistence::testing::TempPostgres;
use serde_json::Value;
use tower::ServiceExt;
use utoipa_axum::router::OpenApiRouter;

use super::support::World;

/// The parts of the row-level security that cover the tables these routes touch, applied as the
/// operator would (each can be run twice).
pub const RLS: [&str; 7] = [
    include_str!("../../../../../crates/persistence/rls/parts/people/admissions.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/platform/bulk.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/people/staff.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/platform/data_records.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/finance/payroll.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/finance/fees.sql"),
    include_str!("../../../../../crates/persistence/rls/parts/finance/accounting.sql"),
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

    pub fn header(&self, name: &str) -> Option<String> {
        self.headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned)
    }
}

pub struct Rig {
    pub world: World,
    pub store: Arc<MemoryStore>,
    pub provider: Arc<Scripted>,
    router: Router,
}

impl Rig {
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
        let router = installed(&world.router, &store, provider.clone());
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
        self.router = installed(&self.world.router, &self.store, self.provider.clone());
    }

    /// The same API with some other provider installed.
    pub fn with_provider(&mut self, provider: Arc<dyn AiProvider>) {
        self.router = installed(&self.world.router, &self.store, provider);
    }

    /// The router as it is without a store or a provider installed.
    pub fn bare(&self) -> Router {
        self.world.router.clone()
    }

    /// The router the application would be without row-level security, with the same store and
    /// provider installed.
    pub fn without_rls(&self) -> Router {
        installed(
            &self.world.without_rls().router,
            &self.store,
            self.provider.clone(),
        )
    }

    /// Only the routes of one module, with this database and the same store and provider behind
    /// them and none of the application's layers around them: what a module's own limits do.
    pub fn only(&self, routes: OpenApiRouter<AppState>) -> Router {
        let (router, _) = routes.split_for_parts();
        let state = AppState::new(self.world.app_pool.clone(), super::support::SECRET, false);
        installed(
            &router.with_state(state),
            &self.store,
            self.provider.clone(),
        )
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

    /// A call that names the institution the tab shows.
    pub async fn in_tab(&self, method: &str, path: &str, cookie: &str, workspace: &str) -> Raw {
        self.raw(
            &self.router,
            method,
            path,
            Some(cookie),
            &[("x-workspace-id", workspace)],
            Vec::new(),
        )
        .await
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

fn installed(base: &Router, store: &Arc<MemoryStore>, provider: Arc<dyn AiProvider>) -> Router {
    base.clone()
        .layer(Extension(Objects::new(store.clone())))
        .layer(Extension(Assistant::new(provider)))
}
