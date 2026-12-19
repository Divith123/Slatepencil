//! Prometheus metrics without a metrics dependency: counters, gauges and fixed-bucket histograms,
//! rendered in the text exposition format.
//!
//! Labels are chosen by the code that records, never by a request: a route's template (`/v1/
//! classes/{id}`), a status class (`2xx`), a topic name. A tenant, person or record id as a label
//! would be both a privacy leak and a cardinality bomb, so a [`Registry`] refuses a label value
//! that is longer than 64 characters or holds anything but letters, digits and `_ . : / { } -`
//! and replaces it with `other`.

use std::{
    collections::BTreeMap,
    fmt::Write as _,
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

/// Latency buckets in seconds.
pub const SECONDS_BUCKETS: [f64; 11] = [
    0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0,
];

type Labels = Vec<(&'static str, String)>;

#[derive(Default)]
struct Histogram {
    buckets: Vec<u64>,
    sum_micros: u64,
    count: u64,
}

#[derive(Default)]
struct Inner {
    counters: BTreeMap<(&'static str, Labels), u64>,
    gauges: BTreeMap<(&'static str, Labels), f64>,
    histograms: BTreeMap<(&'static str, Labels), Histogram>,
    help: BTreeMap<&'static str, &'static str>,
}

/// A set of metrics.
#[derive(Default)]
pub struct Registry {
    inner: Mutex<Inner>,
    dropped: AtomicU64,
}

fn clean(value: &str) -> String {
    let ok = !value.is_empty()
        && value.len() <= 64
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_.:/{}-".contains(c));
    if ok {
        value.to_owned()
    } else {
        "other".to_owned()
    }
}

fn labels(pairs: &[(&'static str, &str)]) -> Labels {
    pairs
        .iter()
        .map(|(name, value)| (*name, clean(value)))
        .collect()
}

impl Registry {
    /// An empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn with<R>(&self, work: impl FnOnce(&mut Inner) -> R) -> Option<R> {
        if let Ok(mut inner) = self.inner.lock() {
            Some(work(&mut inner))
        } else {
            self.dropped.fetch_add(1, Ordering::Relaxed);
            None
        }
    }

    /// Describes a metric on the `# HELP` line.
    pub fn describe(&self, name: &'static str, help: &'static str) {
        self.with(|inner| inner.help.insert(name, help));
    }

    /// Adds to a counter.
    pub fn count(&self, name: &'static str, by: u64, pairs: &[(&'static str, &str)]) {
        self.with(|inner| *inner.counters.entry((name, labels(pairs))).or_default() += by);
    }

    /// Sets a gauge.
    pub fn gauge(&self, name: &'static str, value: f64, pairs: &[(&'static str, &str)]) {
        self.with(|inner| inner.gauges.insert((name, labels(pairs)), value));
    }

    /// Records a duration in seconds.
    pub fn observe(&self, name: &'static str, seconds: f64, pairs: &[(&'static str, &str)]) {
        self.with(|inner| {
            let histogram = inner.histograms.entry((name, labels(pairs))).or_default();
            if histogram.buckets.is_empty() {
                histogram.buckets = vec![0; SECONDS_BUCKETS.len()];
            }
            for (slot, bound) in histogram.buckets.iter_mut().zip(SECONDS_BUCKETS) {
                if seconds <= bound {
                    *slot += 1;
                }
            }
            histogram.count += 1;
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            {
                histogram.sum_micros += (seconds.max(0.0) * 1_000_000.0) as u64;
            }
        });
    }

    /// The text exposition.
    #[must_use]
    pub fn render(&self) -> String {
        let mut out = String::new();
        let Ok(inner) = self.inner.lock() else {
            return out;
        };
        let text = |labels: &Labels, extra: Option<(&str, String)>| -> String {
            let mut pairs: Vec<String> =
                labels.iter().map(|(n, v)| format!("{n}=\"{v}\"")).collect();
            if let Some((n, v)) = extra {
                pairs.push(format!("{n}=\"{v}\""));
            }
            if pairs.is_empty() {
                String::new()
            } else {
                format!("{{{}}}", pairs.join(","))
            }
        };
        let mut seen = Vec::new();
        let mut head = |out: &mut String, name: &'static str, kind: &str| {
            if !seen.contains(&name) {
                seen.push(name);
                if let Some(help) = inner.help.get(name) {
                    let _ = writeln!(out, "# HELP {name} {help}");
                }
                let _ = writeln!(out, "# TYPE {name} {kind}");
            }
        };
        for ((name, l), value) in &inner.counters {
            head(&mut out, name, "counter");
            let _ = writeln!(out, "{name}{} {value}", text(l, None));
        }
        for ((name, l), value) in &inner.gauges {
            head(&mut out, name, "gauge");
            let _ = writeln!(out, "{name}{} {value}", text(l, None));
        }
        for ((name, l), h) in &inner.histograms {
            head(&mut out, name, "histogram");
            for (bound, n) in SECONDS_BUCKETS.iter().zip(&h.buckets) {
                let _ = writeln!(
                    out,
                    "{name}_bucket{} {n}",
                    text(l, Some(("le", bound.to_string())))
                );
            }
            let _ = writeln!(
                out,
                "{name}_bucket{} {}",
                text(l, Some(("le", "+Inf".to_owned()))),
                h.count
            );
            #[allow(clippy::cast_precision_loss)]
            let sum = h.sum_micros as f64 / 1_000_000.0;
            let _ = writeln!(out, "{name}_sum{} {sum}", text(l, None));
            let _ = writeln!(out, "{name}_count{} {}", text(l, None), h.count);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counters_gauges_and_histograms_render_in_the_text_format() {
        let r = Registry::new();
        r.describe("http_requests_total", "Requests answered.");
        r.count(
            "http_requests_total",
            2,
            &[("route", "/v1/classes/{id}"), ("class", "2xx")],
        );
        r.count(
            "http_requests_total",
            1,
            &[("route", "/v1/classes/{id}"), ("class", "2xx")],
        );
        r.gauge("outbox_ready", 7.0, &[]);
        r.observe("http_request_seconds", 0.03, &[("route", "/health")]);
        r.observe("http_request_seconds", 20.0, &[("route", "/health")]);
        let text = r.render();
        assert!(text.contains("# HELP http_requests_total Requests answered."));
        assert!(text.contains("http_requests_total{route=\"/v1/classes/{id}\",class=\"2xx\"} 3"));
        assert!(text.contains("outbox_ready 7"));
        assert!(text.contains("http_request_seconds_bucket{route=\"/health\",le=\"0.05\"} 1"));
        assert!(text.contains("http_request_seconds_bucket{route=\"/health\",le=\"+Inf\"} 2"));
        assert!(text.contains("http_request_seconds_count{route=\"/health\"} 2"));
    }

    #[test]
    fn a_label_value_that_could_identify_someone_is_not_kept() {
        let r = Registry::new();
        r.count("x_total", 1, &[("who", "ada lovelace <ada@example.test>")]);
        r.count("x_total", 1, &[("who", &"a".repeat(65))]);
        r.count("x_total", 1, &[("who", "")]);
        let text = r.render();
        assert!(!text.contains("ada"));
        assert!(text.contains("x_total{who=\"other\"} 3"));
    }
}
