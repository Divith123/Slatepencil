//! Counting requests in fixed windows, in memory.

use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

/// How long a count lasts before it starts again (the legacy throttler's `ttl: 60_000`).
pub const WINDOW: Duration = Duration::from_secs(60);

/// The most counters kept at once. A flood of one-off callers cannot grow memory past this: when
/// the table is full, the counter that started longest ago makes room.
pub const MOST_COUNTERS: usize = 50_000;

#[derive(Debug, Clone, Copy)]
struct Counter {
    started: Instant,
    count: u32,
}

/// The counters, one per (route, caller).
#[derive(Debug)]
pub struct Windows {
    counters: HashMap<String, Counter>,
    swept: Instant,
    most: usize,
}

impl Windows {
    /// An empty table that holds at most `most` counters.
    #[must_use]
    pub fn new(most: usize, now: Instant) -> Self {
        Self {
            counters: HashMap::new(),
            swept: now,
            most: most.max(1),
        }
    }

    /// How many counters are kept.
    #[must_use]
    pub fn len(&self) -> usize {
        self.counters.len()
    }

    /// Whether no counter is kept.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.counters.is_empty()
    }

    /// Counts one request of `who` to `route` and says whether it is allowed.
    ///
    /// The first `limit` requests in a window pass. Later ones are refused until the window ends,
    /// and a refused request is not counted again, so waiting out the window always works.
    ///
    /// # Errors
    ///
    /// The time left until the count starts again.
    ///
    /// ```
    /// use std::time::{Duration, Instant};
    /// use api::limit::Windows;
    ///
    /// let t0 = Instant::now();
    /// let mut windows = Windows::new(100, t0);
    /// assert!(windows.hit("POST /x", "ip:1.2.3.4", 2, t0).is_ok());
    /// assert!(windows.hit("POST /x", "ip:1.2.3.4", 2, t0).is_ok());
    /// assert!(windows.hit("POST /x", "ip:1.2.3.4", 2, t0).is_err());
    /// assert!(windows.hit("POST /x", "ip:9.9.9.9", 2, t0).is_ok());
    /// assert!(windows.hit("POST /x", "ip:1.2.3.4", 2, t0 + Duration::from_secs(61)).is_ok());
    /// ```
    pub fn hit(
        &mut self,
        route: &str,
        who: &str,
        limit: u32,
        now: Instant,
    ) -> Result<(), Duration> {
        self.sweep(now);
        let key = format!("{route}\u{0}{who}");
        if let Some(counter) = self.counters.get_mut(&key) {
            let elapsed = now.saturating_duration_since(counter.started);
            if elapsed >= WINDOW {
                *counter = Counter {
                    started: now,
                    count: 1,
                };
                return Ok(());
            }
            if counter.count >= limit {
                return Err(WINDOW.saturating_sub(elapsed));
            }
            counter.count += 1;
            return Ok(());
        }
        if limit == 0 {
            return Err(WINDOW);
        }
        if self.counters.len() >= self.most {
            self.make_room();
        }
        self.counters.insert(
            key,
            Counter {
                started: now,
                count: 1,
            },
        );
        Ok(())
    }

    /// Drops the counters whose window has ended, at most once a window.
    fn sweep(&mut self, now: Instant) {
        if now.saturating_duration_since(self.swept) < WINDOW {
            return;
        }
        self.swept = now;
        self.counters
            .retain(|_, c| now.saturating_duration_since(c.started) < WINDOW);
    }

    /// Removes the counter that started longest ago.
    fn make_room(&mut self) {
        let oldest = self
            .counters
            .iter()
            .min_by_key(|(_, c)| c.started)
            .map(|(key, _)| key.clone());
        if let Some(key) = oldest {
            self.counters.remove(&key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secs(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    #[test]
    fn a_refused_request_says_how_long_until_the_window_ends() {
        let t0 = Instant::now();
        let mut w = Windows::new(10, t0);
        assert!(w.hit("r", "a", 1, t0).is_ok());
        assert_eq!(w.hit("r", "a", 1, t0 + secs(20)), Err(secs(40)));
        assert_eq!(w.hit("r", "a", 1, t0 + secs(59)), Err(secs(1)));
    }

    #[test]
    fn refused_requests_do_not_extend_the_wait() {
        let t0 = Instant::now();
        let mut w = Windows::new(10, t0);
        w.hit("r", "a", 1, t0).unwrap();
        for second in 1..60 {
            assert!(w.hit("r", "a", 1, t0 + secs(second)).is_err());
        }
        assert!(w.hit("r", "a", 1, t0 + secs(60)).is_ok());
    }

    #[test]
    fn each_route_and_each_caller_has_its_own_count() {
        let t0 = Instant::now();
        let mut w = Windows::new(10, t0);
        assert!(w.hit("one", "a", 1, t0).is_ok());
        assert!(w.hit("one", "a", 1, t0).is_err());
        assert!(w.hit("two", "a", 1, t0).is_ok());
        assert!(w.hit("one", "b", 1, t0).is_ok());
        // "ab" + "c" and "a" + "bc" are different keys.
        assert!(w.hit("ab", "c", 1, t0).is_ok());
        assert!(w.hit("a", "bc", 1, t0).is_ok());
    }

    #[test]
    fn a_limit_of_zero_refuses_everything() {
        let t0 = Instant::now();
        assert_eq!(Windows::new(10, t0).hit("r", "a", 0, t0), Err(WINDOW));
    }

    #[test]
    fn ended_windows_are_swept_and_the_table_never_outgrows_its_cap() {
        let t0 = Instant::now();
        let mut w = Windows::new(3, t0);
        for who in ["a", "b", "c", "d", "e"] {
            w.hit("r", who, 5, t0).unwrap();
            assert!(w.len() <= 3);
        }
        let later = t0 + secs(61);
        w.hit("r", "f", 5, later).unwrap();
        assert_eq!(w.len(), 1, "the old windows were swept away");
        assert!(!w.is_empty());
    }

    #[test]
    fn making_room_removes_the_oldest_counter() {
        let t0 = Instant::now();
        let mut w = Windows::new(2, t0);
        w.hit("r", "old", 1, t0).unwrap();
        w.hit("r", "new", 1, t0 + secs(1)).unwrap();
        w.hit("r", "newest", 1, t0 + secs(2)).unwrap();
        assert!(w.hit("r", "new", 1, t0 + secs(3)).is_err(), "kept");
        assert!(w.hit("r", "old", 1, t0 + secs(3)).is_ok(), "was evicted");
    }
}
