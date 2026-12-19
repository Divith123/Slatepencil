//! Where uploaded files are kept, behind a trait.
//!
//! The legacy talked to an S3-compatible bucket from the request. Here the handlers know only
//! [`ObjectStore`]; which store serves a request is decided by whoever builds the router, who
//! puts an [`Objects`] in the request extensions (`Router::layer(Extension(objects))`). Without
//! one the store is [`Unconfigured`], which is what the legacy did on an installation with no
//! bucket: uploads are answered with 503 and nothing else breaks.
//!
//! A real adapter is not part of this crate yet (no object-storage client is a dependency); see
//! the migration report.

use std::{
    collections::HashMap,
    convert::Infallible,
    future::Future,
    pin::Pin,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

use axum::{extract::FromRequestParts, http::request::Parts};

/// A future the store hands back, so the trait can be used through a pointer.
pub type Boxed<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// The store failed; the cause stays in its own log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoreError;

/// An object read back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stored {
    /// What was kept.
    pub bytes: Vec<u8>,
}

/// An object store. Every method is called outside a database transaction.
pub trait ObjectStore: Send + Sync {
    /// Whether there is a bucket behind this store.
    fn configured(&self) -> bool;

    /// The address `key` is read from when the object is meant to be public (a logo, a picture).
    /// Record files are never given one: they are read through the API.
    fn public_url(&self, key: &str) -> String;

    /// Keeps `bytes` under `key`. `attachment` asks the store to serve it as a download.
    fn put<'a>(
        &'a self,
        key: &'a str,
        bytes: Vec<u8>,
        content_type: &'a str,
        attachment: bool,
    ) -> Boxed<'a, Result<(), StoreError>>;

    /// The object, or `None` when the bucket no longer has it.
    fn get<'a>(&'a self, key: &'a str) -> Boxed<'a, Result<Option<Stored>, StoreError>>;

    /// Removes objects. One that is already gone is not an error and a failure is logged, never
    /// returned.
    fn delete<'a>(&'a self, keys: &'a [String]) -> Boxed<'a, ()>;
}

/// No bucket is set up.
#[derive(Debug, Clone, Copy, Default)]
pub struct Unconfigured;

impl ObjectStore for Unconfigured {
    fn configured(&self) -> bool {
        false
    }

    fn public_url(&self, key: &str) -> String {
        key.to_owned()
    }

    fn put<'a>(
        &'a self,
        _: &'a str,
        _: Vec<u8>,
        _: &'a str,
        _: bool,
    ) -> Boxed<'a, Result<(), StoreError>> {
        Box::pin(std::future::ready(Err(StoreError)))
    }

    fn get<'a>(&'a self, _: &'a str) -> Boxed<'a, Result<Option<Stored>, StoreError>> {
        Box::pin(std::future::ready(Err(StoreError)))
    }

    fn delete<'a>(&'a self, _: &'a [String]) -> Boxed<'a, ()> {
        Box::pin(std::future::ready(()))
    }
}

/// A store that keeps objects in memory: for development without a bucket and for tests.
#[derive(Debug, Default)]
pub struct MemoryStore {
    objects: Mutex<HashMap<String, (Vec<u8>, String)>>,
    refuse_puts: AtomicBool,
}

impl MemoryStore {
    /// Makes every later `put` fail, to prove a request undoes what it did.
    pub fn refuse_puts(&self, refuse: bool) {
        self.refuse_puts.store(refuse, Ordering::SeqCst);
    }

    /// The keys held now, sorted.
    #[must_use]
    pub fn keys(&self) -> Vec<String> {
        let mut keys: Vec<String> = self
            .objects
            .lock()
            .map_or_default(|held| held.keys().cloned().collect());
        keys.sort();
        keys
    }

    /// Takes objects out without going through the trait, to stand for a bucket that lost them.
    pub fn delete_for_test(&self, keys: &[String]) {
        if let Ok(mut held) = self.objects.lock() {
            for key in keys {
                held.remove(key);
            }
        }
    }

    /// What is kept under `key`, with the type it was kept as.
    #[must_use]
    pub fn read(&self, key: &str) -> Option<(Vec<u8>, String)> {
        self.objects.lock().ok()?.get(key).cloned()
    }
}

impl ObjectStore for MemoryStore {
    fn configured(&self) -> bool {
        true
    }

    fn public_url(&self, key: &str) -> String {
        format!("memory://assets/{key}")
    }

    fn put<'a>(
        &'a self,
        key: &'a str,
        bytes: Vec<u8>,
        content_type: &'a str,
        _: bool,
    ) -> Boxed<'a, Result<(), StoreError>> {
        let kept = if self.refuse_puts.load(Ordering::SeqCst) {
            Err(StoreError)
        } else {
            self.objects
                .lock()
                .map(|mut held| {
                    held.insert(key.to_owned(), (bytes, content_type.to_owned()));
                })
                .map_err(|_| StoreError)
        };
        Box::pin(std::future::ready(kept))
    }

    fn get<'a>(&'a self, key: &'a str) -> Boxed<'a, Result<Option<Stored>, StoreError>> {
        let found = self
            .objects
            .lock()
            .map(|held| {
                held.get(key).map(|(bytes, _)| Stored {
                    bytes: bytes.clone(),
                })
            })
            .map_err(|_| StoreError);
        Box::pin(std::future::ready(found))
    }

    fn delete<'a>(&'a self, keys: &'a [String]) -> Boxed<'a, ()> {
        if let Ok(mut held) = self.objects.lock() {
            for key in keys {
                held.remove(key);
            }
        }
        Box::pin(std::future::ready(()))
    }
}

/// The store a request uses: whatever the router was built with, else [`Unconfigured`].
#[derive(Clone)]
pub struct Objects(pub Arc<dyn ObjectStore>);

impl Objects {
    /// Wraps a store.
    #[must_use]
    pub fn new(store: Arc<dyn ObjectStore>) -> Self {
        Self(store)
    }
}

impl std::ops::Deref for Objects {
    type Target = dyn ObjectStore;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Objects {
    type Rejection = Infallible;

    #[allow(clippy::unused_async_trait_impl)] // the trait's signature is async
    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        Ok(parts
            .extensions
            .get::<Self>()
            .cloned()
            .unwrap_or_else(|| Self(Arc::new(Unconfigured))))
    }
}
