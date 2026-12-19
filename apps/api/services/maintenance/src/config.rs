//! What the maintenance process reads from its environment, validated before anything runs.

use std::net::SocketAddr;

use observability::Secret;

/// Why the configuration is unusable.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ConfigError {
    /// A required variable is missing or empty.
    #[error("{0} is not set")]
    Missing(&'static str),
    /// A variable has a value that cannot be used.
    #[error("{name} is not usable: {reason}")]
    Invalid {
        /// The variable.
        name: &'static str,
        /// What is wrong, without echoing a value.
        reason: &'static str,
    },
}

/// Everything the maintenance process reads.
#[derive(Debug, Clone)]
pub struct Config {
    /// The database (`DATABASE_URL`). The role must be able to delete from the tables the tasks
    /// clean, across institutions, so it is the owner or has `BYPASSRLS`.
    pub database_url: Secret,
    /// Count what would be removed and remove nothing (`SLATEPENCIL_MAINTENANCE_DRY_RUN=true`).
    pub dry_run: bool,
    /// Run every task once, one after the other, and exit (`SLATEPENCIL_MAINTENANCE_ONCE=true`),
    /// for a scheduler outside the process.
    pub once: bool,
    /// Rows one statement may touch (`SLATEPENCIL_MAINTENANCE_BATCH`, 1 to 10000, default 1000).
    pub batch: i64,
    /// Statements one run of one task may make (`SLATEPENCIL_MAINTENANCE_MAX_BATCHES`, 1 to 1000,
    /// default 50).
    pub max_batches: u32,
    /// Where to serve `/metrics` and `/health` (`SLATEPENCIL_MAINTENANCE_METRICS_BIND`). Keep it
    /// off the public network.
    pub metrics_bind: Option<SocketAddr>,
    /// The most database connections (`DB_MAX_CONNECTIONS`, 2 to 100, default 10). A running task
    /// holds one for its lock and uses another for its statements.
    pub db_max_connections: u32,
}

fn number<T: std::str::FromStr + PartialOrd + Copy>(
    value: Option<String>,
    name: &'static str,
    default: T,
    range: (T, T),
) -> Result<T, ConfigError> {
    match value {
        None => Ok(default),
        Some(text) => text
            .trim()
            .parse::<T>()
            .ok()
            .filter(|n| *n >= range.0 && *n <= range.1)
            .ok_or(ConfigError::Invalid {
                name,
                reason: "outside the allowed range",
            }),
    }
}

impl Config {
    /// Reads and validates the environment through `get`.
    ///
    /// # Errors
    ///
    /// [`ConfigError`] for the first missing or unusable variable.
    ///
    /// ```
    /// use maintenance::config::Config;
    ///
    /// let env = |name: &str| (name == "DATABASE_URL").then(|| "postgres://u@localhost/db".to_owned());
    /// let config = Config::from_lookup(env).unwrap();
    /// assert_eq!((config.batch, config.max_batches, config.dry_run), (1000, 50, false));
    /// ```
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let flag = |name: &str| get(name).is_some_and(|v| v.trim() == "true");
        let metrics_bind = match get("SLATEPENCIL_MAINTENANCE_METRICS_BIND") {
            None => None,
            Some(v) => Some(v.parse().map_err(|_| ConfigError::Invalid {
                name: "SLATEPENCIL_MAINTENANCE_METRICS_BIND",
                reason: "not an address like 127.0.0.1:4102",
            })?),
        };
        Ok(Self {
            database_url: Secret::new(
                get("DATABASE_URL")
                    .filter(|v| !v.trim().is_empty())
                    .ok_or(ConfigError::Missing("DATABASE_URL"))?,
            ),
            dry_run: flag("SLATEPENCIL_MAINTENANCE_DRY_RUN"),
            once: flag("SLATEPENCIL_MAINTENANCE_ONCE"),
            batch: number(
                get("SLATEPENCIL_MAINTENANCE_BATCH"),
                "SLATEPENCIL_MAINTENANCE_BATCH",
                1_000,
                (1, 10_000),
            )?,
            max_batches: number(
                get("SLATEPENCIL_MAINTENANCE_MAX_BATCHES"),
                "SLATEPENCIL_MAINTENANCE_MAX_BATCHES",
                50,
                (1, 1_000),
            )?,
            metrics_bind,
            db_max_connections: number(
                get("DB_MAX_CONNECTIONS"),
                "DB_MAX_CONNECTIONS",
                10,
                (2, 100),
            )?,
        })
    }

    /// Reads the process environment.
    ///
    /// # Errors
    ///
    /// [`ConfigError`] for the first missing or unusable variable.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| {
            pairs
                .iter()
                .find(|(k, _)| *k == name)
                .map(|(_, v)| (*v).to_owned())
        }
    }

    #[test]
    fn the_database_is_required_and_the_limits_are_checked() {
        assert_eq!(
            Config::from_lookup(env(&[])).unwrap_err(),
            ConfigError::Missing("DATABASE_URL")
        );
        let with = |extra: (&'static str, &'static str)| {
            Config::from_lookup(env(&[("DATABASE_URL", "postgres://u@h/d"), extra]))
        };
        assert!(with(("SLATEPENCIL_MAINTENANCE_BATCH", "0")).is_err());
        assert!(with(("SLATEPENCIL_MAINTENANCE_BATCH", "10001")).is_err());
        assert!(with(("SLATEPENCIL_MAINTENANCE_BATCH", "many")).is_err());
        assert_eq!(
            with(("SLATEPENCIL_MAINTENANCE_BATCH", "250"))
                .unwrap()
                .batch,
            250
        );
        assert!(with(("SLATEPENCIL_MAINTENANCE_MAX_BATCHES", "0")).is_err());
        assert!(with(("DB_MAX_CONNECTIONS", "1")).is_err());
        assert!(with(("SLATEPENCIL_MAINTENANCE_METRICS_BIND", "everywhere")).is_err());
        assert!(
            with(("SLATEPENCIL_MAINTENANCE_DRY_RUN", "true"))
                .unwrap()
                .dry_run
        );
        assert!(
            !with(("SLATEPENCIL_MAINTENANCE_DRY_RUN", "yes"))
                .unwrap()
                .dry_run,
            "only the word true turns it on"
        );
        assert!(with(("SLATEPENCIL_MAINTENANCE_ONCE", "true")).unwrap().once);
    }
}
