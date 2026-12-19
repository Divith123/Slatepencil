//! Differential-parity harness.
//!
//! The legacy TypeScript runs on deterministic seeds (see `parity/gen/*.ts`) and writes
//! `{ seed, input, output }` cases to `parity/fixtures/<name>.json`. A Rust test loads the same
//! file, runs the Rust implementation on each `input`, and asks this crate to compare the result
//! with the recorded `output`.
//!
//! Integers and strings must match exactly. Floating-point numbers may differ by at most the
//! epsilon the caller documents; money is whole minor units and always uses epsilon `0.0`.
//!
//! ```
//! use parity_kit::{compare, Report};
//! use serde_json::json;
//!
//! let mut report = Report::new("demo", 0.0);
//! report.record(1, compare(&json!({"a": [1, 2]}), &json!({"a": [1, 2]}), 0.0));
//! report.record(2, compare(&json!({"a": [1, 2]}), &json!({"a": [1, 3]}), 0.0));
//! assert_eq!(report.tested(), 2);
//! assert_eq!(report.passed(), 1);
//! ```

#![forbid(unsafe_code)]

mod compare;
mod fixture;
mod report;

pub use compare::{Mismatch, compare};
pub use fixture::{Case, Fixture, FixtureError};
pub use report::Report;

use serde_json::Value;

/// Loads fixture `name`, runs `rust` on every recorded `input`, and compares with the recorded
/// `output` at `epsilon`. Prints the `PARITY ...` summary line.
///
/// # Errors
///
/// A message when the fixture cannot be loaded, is empty, or any seed diverged.
pub fn run(name: &str, epsilon: f64, mut rust: impl FnMut(&Value) -> Value) -> Result<(), String> {
    let fixture = Fixture::load(name).map_err(|e| e.to_string())?;
    let mut report = Report::new(name, epsilon);
    for case in &fixture.cases {
        let actual = rust(&case.input);
        report.record(case.seed, compare(&actual, &case.output, epsilon));
    }
    report.finish()
}
