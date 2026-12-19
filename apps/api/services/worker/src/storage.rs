//! Removing files that belonged to something that was deleted.
//!
//! The API keeps files behind its `ObjectStore`; the worker needs only the one thing it does not
//! do inside a request: take files out of the bucket. No object-storage client is a dependency of
//! the workspace yet, so the only deleter today is [`NoBucket`], which says so. An adapter for a
//! bucket implements [`ObjectDeleter`] and is handed to [`crate::consumers::Deps`].

use std::{future::Future, pin::Pin};

/// Why files could not be removed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DeleteError {
    /// The bucket is down or refused the call: try again later.
    #[error("{0}")]
    Transient(String),
    /// There is nothing to delete with: no bucket is configured for this worker.
    #[error("no object store is configured for the worker")]
    NotConfigured,
}

/// What [`ObjectDeleter::delete`] returns.
pub type DeleteFuture<'a> = Pin<Box<dyn Future<Output = Result<(), DeleteError>> + Send + 'a>>;

/// Removes objects from the bucket. Called outside any database transaction.
pub trait ObjectDeleter: Send + Sync + 'static {
    /// Removes `keys`. A key that is already gone is not an error.
    fn delete<'a>(&'a self, keys: &'a [String]) -> DeleteFuture<'a>;
}

/// No bucket is set up for the worker. Every call fails with [`DeleteError::NotConfigured`], so an
/// event that names files is set aside for an operator instead of being finished while the files
/// stay: the keys remain in the dead event until a deleter exists and the event is sent again.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoBucket;

impl ObjectDeleter for NoBucket {
    fn delete<'a>(&'a self, _: &'a [String]) -> DeleteFuture<'a> {
        Box::pin(std::future::ready(Err(DeleteError::NotConfigured)))
    }
}
