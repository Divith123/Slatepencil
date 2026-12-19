//! The contract every endpoint keeps: how errors look.
//!
//! [`problem`]: RFC 9457 `application/problem+json` with stable machine-readable codes.

#![forbid(unsafe_code)]

pub mod problem;

pub use problem::{ApiError, Problem};
