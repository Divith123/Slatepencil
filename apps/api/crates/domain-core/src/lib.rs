//! Domain primitives every other Slatepencil crate builds on.
//!
//! - [`money`]: amounts are whole minor units (`i64`); this module reads and writes them the way
//!   the legacy `@repo/shared/money` did, currency by currency.
//! - [`ids`]: typed identifiers, so a workspace id cannot be passed where a student id belongs.
//! - [`calendar`]: real days, weekday masks, time windows and the way a date is written.
//! - [`idempotency`]: the key a caller sends on a write, and the hash that tells a retry from a different request.
//! - [`security`]: the security-log kinds and password limits the API and web agree on.
//!
//! Nothing here performs I/O.

#![forbid(unsafe_code)]

pub mod calendar;
pub mod idempotency;
pub mod ids;
pub mod loose;
pub mod money;
pub mod names;
pub mod security;
pub mod text;
