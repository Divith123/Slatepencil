//! What an operator watches: how each task is doing, and how long ago it last succeeded.

use std::time::{SystemTime, UNIX_EPOCH};

use jobs::schedule::{Observer, Outcome};
use observability::metrics::Registry;

/// The process's metrics. Task names are the only labels; no tenant, person or record id ever
/// becomes one.
pub struct Metrics {
    registry: Registry,
}

impl Default for Metrics {
    fn default() -> Self {
        Self::new()
    }
}

impl Metrics {
    /// An empty set.
    #[must_use]
    pub fn new() -> Self {
        let registry = Registry::new();
        registry.describe(
            "maintenance_runs_total",
            "Runs of each task by outcome: ran, skipped (another instance held the lock) or failed.",
        );
        registry.describe(
            "maintenance_rows_total",
            "Rows removed or changed by each task (in a dry run, rows that would have been).",
        );
        registry.describe("maintenance_run_seconds", "How long each task's runs took.");
        registry.describe(
            "maintenance_backlog",
            "1 when a task's last run stopped with work left, 0 when it caught up.",
        );
        registry.describe(
            "maintenance_last_success_timestamp_seconds",
            "When each task last ran to the end, in seconds since the epoch.",
        );
        Self { registry }
    }

    /// The text exposition.
    #[must_use]
    pub fn render(&self) -> String {
        self.registry.render()
    }
}

impl Observer for Metrics {
    fn finished(&self, task: &'static str, outcome: &Outcome) {
        let label = [("task", task)];
        match outcome {
            Outcome::Ran { report, elapsed } => {
                self.registry.count(
                    "maintenance_runs_total",
                    1,
                    &[("task", task), ("outcome", "ran")],
                );
                self.registry
                    .count("maintenance_rows_total", report.rows, &label);
                self.registry
                    .observe("maintenance_run_seconds", elapsed.as_secs_f64(), &label);
                self.registry.gauge(
                    "maintenance_backlog",
                    if report.more { 1.0 } else { 0.0 },
                    &label,
                );
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0.0, |d| d.as_secs_f64());
                self.registry
                    .gauge("maintenance_last_success_timestamp_seconds", now, &label);
            }
            Outcome::Skipped => self.registry.count(
                "maintenance_runs_total",
                1,
                &[("task", task), ("outcome", "skipped")],
            ),
            Outcome::Failed(_) => self.registry.count(
                "maintenance_runs_total",
                1,
                &[("task", task), ("outcome", "failed")],
            ),
        }
    }
}
