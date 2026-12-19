//! Seed-by-seed bookkeeping and the line the telemetry ledger is fed from.

use crate::Mismatch;

/// Collects per-seed outcomes for one fixture.
#[derive(Debug)]
pub struct Report {
    name: String,
    epsilon: f64,
    tested: usize,
    passed: usize,
    max_abs_error: f64,
    failures: Vec<(u64, Mismatch)>,
}

impl Report {
    /// Starts a report for fixture `name` compared at `epsilon`.
    #[must_use]
    pub fn new(name: &str, epsilon: f64) -> Self {
        Self {
            name: name.to_owned(),
            epsilon,
            tested: 0,
            passed: 0,
            max_abs_error: 0.0,
            failures: Vec::new(),
        }
    }

    /// Records the outcome of one seed. `Ok` carries the largest numeric difference seen.
    pub fn record(&mut self, seed: u64, outcome: Result<f64, Mismatch>) {
        self.tested += 1;
        match outcome {
            Ok(error) => {
                self.passed += 1;
                self.max_abs_error = self.max_abs_error.max(error);
            }
            Err(mismatch) => self.failures.push((seed, mismatch)),
        }
    }

    /// Seeds compared so far.
    #[must_use]
    pub fn tested(&self) -> usize {
        self.tested
    }

    /// Seeds whose output matched.
    #[must_use]
    pub fn passed(&self) -> usize {
        self.passed
    }

    /// The machine-readable line `scripts/parity-log` greps for.
    #[must_use]
    pub fn summary_line(&self) -> String {
        format!(
            "PARITY {} seeds_tested={} seeds_passed={} max_abs_error={:e} epsilon={:e}",
            self.name, self.tested, self.passed, self.max_abs_error, self.epsilon
        )
    }

    /// Prints the summary line and returns `Err` listing the first failing seeds.
    ///
    /// # Errors
    ///
    /// A message naming up to five diverging seeds and where each first differed.
    pub fn finish(self) -> Result<(), String> {
        println!("{}", self.summary_line());
        if self.failures.is_empty() && self.tested > 0 {
            return Ok(());
        }
        if self.tested == 0 {
            return Err(format!("{}: fixture held no cases", self.name));
        }
        let shown: Vec<String> = self
            .failures
            .iter()
            .take(5)
            .map(|(seed, m)| format!("seed {seed}: {m}"))
            .collect();
        Err(format!(
            "{}: {} of {} seeds diverged\n{}",
            self.name,
            self.failures.len(),
            self.tested,
            shown.join("\n")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Mismatch;

    fn bad() -> Mismatch {
        Mismatch {
            path: "$.x".into(),
            expected: "1".into(),
            actual: "2".into(),
        }
    }

    #[test]
    fn a_clean_run_finishes_ok_and_prints_the_machine_readable_line() {
        let mut report = Report::new("demo", 1e-9);
        report.record(1, Ok(0.0));
        report.record(2, Ok(5e-10));
        assert_eq!(
            report.summary_line(),
            "PARITY demo seeds_tested=2 seeds_passed=2 max_abs_error=5e-10 epsilon=1e-9"
        );
        assert!(report.finish().is_ok());
    }

    #[test]
    fn failures_are_listed_by_seed_and_no_more_than_five() {
        let mut report = Report::new("demo", 0.0);
        for seed in 1..=8 {
            report.record(seed, Err(bad()));
        }
        let message = report.finish().unwrap_err();
        assert!(
            message.contains("8 of 8 seeds diverged")
                && message.contains("seed 5:")
                && !message.contains("seed 6:")
        );
    }

    #[test]
    fn a_fixture_with_no_cases_proves_nothing_and_fails() {
        assert!(
            Report::new("empty", 0.0)
                .finish()
                .unwrap_err()
                .contains("no cases")
        );
    }
}
