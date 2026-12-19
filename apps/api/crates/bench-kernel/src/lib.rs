//! A deterministic workload for comparing the legacy TypeScript with the Rust port.
//!
//! One *batch* is what the fee desk does for one payment, drawn from a seed: eight charges are
//! generated, a payment is allocated over them oldest-due-first, each charge's status is read, the
//! amount is formatted for the receipt and parsed back from the form field. Every number the batch
//! produces is folded into a 32-bit FNV-1a checksum. The legacy `parity/bench/kernel.ts` does the
//! same with the real TypeScript; **equal checksums over the same seeds prove both sides did the
//! same work**, which is what makes their timings comparable.
//!
//! Two Rust implementations exist on purpose:
//!
//! - [`safe`]: the idiomatic port, calling the production crates.
//! - [`soa`]: the same arithmetic over columns with scratch buffers reused across batches, so the
//!   hot loop allocates nothing.
//!
//! Their checksums must equal each other and the TypeScript's.

#![forbid(unsafe_code)]

pub mod checksum;
pub mod prng;
pub mod safe;
pub mod soa;

/// Charges per batch.
pub const CHARGES: usize = 8;
/// The currencies the batches rotate through.
pub const CURRENCIES: [&str; 5] = ["USD", "INR", "JPY", "KWD", "EUR"];
