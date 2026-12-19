//! What every Slatepencil process shares so it can be watched without leaking what it holds.
//!
//! - [`Secret`]: a value that prints as `Secret(***)`, so it cannot reach a log by accident.
//! - [`init_tracing`]: JSON logs with a service name, filtered by `RUST_LOG`.
//! - [`shutdown`]: resolves on Ctrl-C or SIGTERM.
//! - [`metrics`]: Prometheus text exposition with a fixed label set (no tenant, person or record
//!   ids ever become a label).
//! - `endpoint` (feature `serve`): the private `/metrics` and `/health` address a process serves.

#![forbid(unsafe_code)]

#[cfg(feature = "serve")]
pub mod endpoint;
pub mod metrics;

use std::fmt;

use tracing_subscriber::EnvFilter;

/// A secret that never prints.
///
/// ```
/// use observability::Secret;
///
/// let secret = Secret::new("hunter2".to_owned());
/// assert_eq!(format!("{secret:?}"), "Secret(***)");
/// assert_eq!(secret.expose(), "hunter2");
/// ```
#[derive(Clone)]
pub struct Secret(String);

impl Secret {
    /// Wraps a secret.
    #[must_use]
    pub fn new(value: String) -> Self {
        Self(value)
    }

    /// The secret itself, for the one place that needs it.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(***)")
    }
}

/// Starts JSON logging for `service`, at the level `RUST_LOG` asks for (default `info`).
pub fn init_tracing(service: &'static str) {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .json()
        .init();
    tracing::info!(service, "starting");
}

/// Resolves when the process is asked to stop: Ctrl-C, or SIGTERM on Unix.
pub async fn shutdown() {
    let terminate = async {
        #[cfg(unix)]
        if let Ok(mut signal) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            signal.recv().await;
            return;
        }
        std::future::pending::<()>().await;
    };
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {},
        () = terminate => {},
    }
}
