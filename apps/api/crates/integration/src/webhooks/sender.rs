//! Posting a body to a stranger's server without letting it reach inside.
//!
//! A receiver must answer where it was sent (a redirect is not followed), nothing it says is read
//! or stored, it has a few seconds to answer, and the address that is connected to is the one that
//! was checked: the check happens in the name lookup itself, so a name that resolves somewhere
//! private (now, or after being checked) cannot be reached, and an address written into the URL is
//! checked before anything is sent. No system proxy is used, because one would route around the
//! check.

use std::{
    error::Error as _,
    net::SocketAddr,
    sync::Arc,
    time::{Duration, Instant},
};

use domain_operations::webhooks::{retry::TIMEOUT_SECONDS, ssrf::is_internal};
use reqwest::{
    Client, Url,
    dns::{Addrs, Name, Resolve, Resolving},
    redirect::Policy,
};

/// How the receiver answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PostResult {
    /// The HTTP status.
    pub status: u16,
    /// Milliseconds from sending to the answer.
    pub ms: u64,
}

/// Why a post could not be made, in a sentence that names no address and quotes no answer.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct SendError(pub String);

const PRIVATE: &str = "That address points to a private network, which is not allowed.";

/// Marks a lookup that found only private addresses.
#[derive(Debug, thiserror::Error)]
#[error("{PRIVATE}")]
struct Blocked;

/// Looks a name up and keeps only the addresses allowed.
struct GuardedLookup {
    allow_internal: bool,
}

impl Resolve for GuardedLookup {
    fn resolve(&self, name: Name) -> Resolving {
        let allow = self.allow_internal;
        Box::pin(async move {
            let found = tokio::net::lookup_host((name.as_str(), 0)).await?;
            let kept: Vec<SocketAddr> = found
                .filter(|address| allow || !is_internal(&address.ip().to_string()))
                .collect();
            if kept.is_empty() {
                return Err(Box::new(Blocked) as Box<dyn std::error::Error + Send + Sync>);
            }
            Ok(Box::new(kept.into_iter()) as Addrs)
        })
    }
}

/// Sends webhook deliveries.
#[derive(Clone)]
pub struct Sender {
    client: Client,
    allow_internal: bool,
    timeout: Duration,
}

impl Sender {
    /// A sender. Development and tests send to this machine (`allow_internal`); production never
    /// does.
    ///
    /// # Errors
    ///
    /// [`SendError`] if the HTTP client cannot be built (no TLS roots).
    pub fn new(allow_internal: bool) -> Result<Self, SendError> {
        Self::with_timeout(allow_internal, Duration::from_secs(TIMEOUT_SECONDS))
    }

    /// A sender with another timeout, for tests.
    ///
    /// # Errors
    ///
    /// [`SendError`] if the HTTP client cannot be built.
    pub fn with_timeout(allow_internal: bool, timeout: Duration) -> Result<Self, SendError> {
        let client = Client::builder()
            .redirect(Policy::none())
            .no_proxy()
            .timeout(timeout)
            .connect_timeout(timeout)
            .dns_resolver(Arc::new(GuardedLookup { allow_internal }))
            .pool_max_idle_per_host(0)
            .build()
            .map_err(|_| SendError("The receiver could not be reached.".to_owned()))?;
        Ok(Self {
            client,
            allow_internal,
            timeout,
        })
    }

    /// Posts `body` to `target` with `headers` and reports the status. The answer's body is dropped
    /// unread.
    ///
    /// # Errors
    ///
    /// [`SendError`] with a sentence that is safe to show and to store.
    pub async fn post(
        &self,
        target: &str,
        headers: &[(&str, String)],
        body: String,
    ) -> Result<PostResult, SendError> {
        let url =
            Url::parse(target).map_err(|_| SendError("The address is not valid.".to_owned()))?;
        if !matches!(url.scheme(), "http" | "https") {
            return Err(SendError("The address is not valid.".to_owned()));
        }
        if !self.allow_internal {
            let host = url.host_str().unwrap_or_default().trim_matches(['[', ']']);
            if host.parse::<std::net::IpAddr>().is_ok() && is_internal(host) {
                return Err(SendError(PRIVATE.to_owned()));
            }
        }
        let started = Instant::now();
        let mut request = self.client.post(url).body(body);
        for (name, value) in headers {
            request = request.header(*name, value);
        }
        let response = request
            .send()
            .await
            .map_err(|error| explain(&error, self.timeout))?;
        let ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        Ok(PostResult {
            status: response.status().as_u16(),
            ms,
        })
    }
}

/// What went wrong in a sentence, without the receiver's own words or any address inside.
fn explain(error: &reqwest::Error, timeout: Duration) -> SendError {
    let mut chain = vec![error.to_string()];
    let mut source = error.source();
    let mut blocked = false;
    let mut refused = false;
    let mut reset = false;
    while let Some(cause) = source {
        blocked |= cause.downcast_ref::<Blocked>().is_some();
        if let Some(io) = cause.downcast_ref::<std::io::Error>() {
            refused |= io.kind() == std::io::ErrorKind::ConnectionRefused;
            reset |= matches!(
                io.kind(),
                std::io::ErrorKind::ConnectionReset
                    | std::io::ErrorKind::BrokenPipe
                    | std::io::ErrorKind::UnexpectedEof
            );
        }
        chain.push(cause.to_string());
        source = cause.source();
    }
    let text = chain.join(" ").to_lowercase();
    let sentence = if blocked {
        PRIVATE.to_owned()
    } else if error.is_timeout() {
        format!("No answer in {} seconds.", timeout.as_secs().max(1))
    } else if text.contains("dns error")
        || text.contains("failed to lookup")
        || text.contains("no such host")
        || text.contains("nodename nor servname")
    {
        "The address could not be found.".to_owned()
    } else if refused {
        "The receiver refused the connection.".to_owned()
    } else if text.contains("certificate") || text.contains("handshake") || text.contains("tls") {
        "The receiver's certificate could not be trusted.".to_owned()
    } else if reset {
        "The connection was dropped.".to_owned()
    } else {
        "The receiver could not be reached.".to_owned()
    };
    SendError(sentence)
}
