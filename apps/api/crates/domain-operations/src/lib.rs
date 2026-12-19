//! Rules for the parts of Slatepencil that talk to systems outside it or run work for the school:
//! webhook signing, the address guard that keeps a webhook away from private networks, API keys,
//! forms, requests, workflows and spreadsheet imports.
//!
//! Notices, messages and data records are not ported yet.
//!
//! Nothing here performs I/O. Sending a webhook (DNS, TCP, TLS, the timeout, refusing redirects)
//! belongs to `crates/integration`, which calls [`webhooks::ssrf`] on **the address it is about to
//! connect to**, not on the name, exactly as the legacy `post` does.

#![forbid(unsafe_code)]

pub mod bulk;
pub mod forms;
pub mod integrations;
pub mod js;
pub mod mail;
pub mod requests;
pub mod retention;
pub mod webhooks;
pub mod workflows;
