//! Configuration, read once from the environment at start-up and validated before anything binds.

use std::{fmt, net::SocketAddr};

use crate::{
    limit::Proxies,
    web::{WebSettings, proxy::AuthUpstream},
};

/// A secret that never prints.
#[derive(Clone)]
pub struct Secret(String);

impl Secret {
    /// Wraps a secret.
    #[must_use]
    pub fn new(value: String) -> Self {
        Self(value)
    }

    /// The secret itself, for the one place that needs it.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(***)")
    }
}

/// Everything the API reads from its environment.
#[derive(Debug, Clone)]
pub struct Config {
    /// Where to listen (`SLATEPENCIL_API_BIND`, default `127.0.0.1:4100`).
    pub bind: SocketAddr,
    /// The database (`DATABASE_URL`). Connect as a role that is neither superuser nor table owner,
    /// so row-level security applies.
    pub database_url: Secret,
    /// The sign-in library's secret (`BETTER_AUTH_SECRET`, at least 32 characters), used only to
    /// check the signature of session cookies.
    pub auth_secret: Secret,
    /// Whether cookies carry the `__Secure-` prefix, as better-auth does when served over HTTPS
    /// (`SLATEPENCIL_SECURE_COOKIES`, default false).
    pub secure_cookies: bool,
    /// The most database connections the pool opens (`DB_MAX_CONNECTIONS`, default 16).
    pub db_max_connections: u32,
    /// Proxies whose `X-Forwarded-For` is believed when counting requests per address
    /// (`TRUSTED_PROXIES`, a comma-separated list of addresses and CIDR ranges; default none).
    pub trusted_proxies: Proxies,
    /// The browser surface (`SLATEPENCIL_WEB_DIST`, `SLATEPENCIL_AUTH_SOCKET`, `SLATEPENCIL_AUTH_ORIGIN`,
    /// `SLATEPENCIL_ALLOWED_ORIGINS`); all optional.
    pub web: WebSettings,
}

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
        /// What is wrong, without echoing a secret.
        reason: &'static str,
    },
}

impl Config {
    /// Reads and validates the environment through `get`, so tests need not touch the process
    /// environment.
    ///
    /// # Errors
    ///
    /// [`ConfigError`] for the first missing or unusable variable.
    ///
    /// ```
    /// use api::config::Config;
    ///
    /// let env = |name: &str| match name {
    ///     "DATABASE_URL" => Some("postgres://u@localhost/db".to_owned()),
    ///     "BETTER_AUTH_SECRET" => Some("x".repeat(32)),
    ///     _ => None,
    /// };
    /// let config = Config::from_lookup(env).unwrap();
    /// assert_eq!(config.bind.port(), 4100);
    /// assert!(format!("{config:?}").contains("Secret(***)"));
    /// ```
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let required = |name: &'static str| {
            get(name)
                .filter(|v| !v.trim().is_empty())
                .ok_or(ConfigError::Missing(name))
        };
        let auth_secret = required("BETTER_AUTH_SECRET")?;
        if auth_secret.len() < 32 {
            return Err(ConfigError::Invalid {
                name: "BETTER_AUTH_SECRET",
                reason: "must be at least 32 characters",
            });
        }
        let bind = get("SLATEPENCIL_API_BIND")
            .unwrap_or_else(|| "127.0.0.1:4100".to_owned())
            .parse()
            .map_err(|_| ConfigError::Invalid {
                name: "SLATEPENCIL_API_BIND",
                reason: "not an address like 127.0.0.1:4100",
            })?;
        let db_max_connections = match get("DB_MAX_CONNECTIONS") {
            None => 16,
            Some(v) => v
                .parse::<u32>()
                .ok()
                .filter(|n| (1..=200).contains(n))
                .ok_or(ConfigError::Invalid {
                    name: "DB_MAX_CONNECTIONS",
                    reason: "must be 1 to 200",
                })?,
        };
        let trusted_proxies =
            Proxies::parse(&get("TRUSTED_PROXIES").unwrap_or_default()).map_err(|_| {
                ConfigError::Invalid {
                    name: "TRUSTED_PROXIES",
                    reason: "must list IP addresses or CIDR ranges",
                }
            })?;
        let secure_cookies = get("SLATEPENCIL_SECURE_COOKIES").is_some_and(|v| v == "true");
        let auth = AuthUpstream::from_lookup(&get)?;
        let web = WebSettings {
            dist: get("SLATEPENCIL_WEB_DIST")
                .filter(|v| !v.trim().is_empty())
                .map(Into::into),
            auth,
            allowed_origins: get("SLATEPENCIL_ALLOWED_ORIGINS")
                .unwrap_or_default()
                .split(',')
                .map(|v| v.trim().trim_end_matches('/').to_owned())
                .filter(|v| !v.is_empty())
                .collect(),
            https: secure_cookies,
        };
        Ok(Self {
            bind,
            database_url: Secret::new(required("DATABASE_URL")?),
            auth_secret: Secret::new(auth_secret),
            secure_cookies,
            db_max_connections,
            trusted_proxies,
            web,
        })
    }

    /// Reads the process environment.
    ///
    /// # Errors
    ///
    /// See [`Config::from_lookup`].
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |name| {
            pairs
                .iter()
                .find(|(k, _)| *k == name)
                .map(|(_, v)| (*v).to_owned())
        }
    }

    const SECRET: &str = "0123456789abcdef0123456789abcdef";

    #[test]
    fn trusted_proxies_are_optional_and_a_bad_entry_stops_start_up() {
        let none = Config::from_lookup(env(&[
            ("DATABASE_URL", "postgres://u@h/d"),
            ("BETTER_AUTH_SECRET", SECRET),
        ]))
        .unwrap();
        assert_eq!(none.trusted_proxies, Proxies::none());
        let bad = Config::from_lookup(env(&[
            ("DATABASE_URL", "postgres://u@h/d"),
            ("BETTER_AUTH_SECRET", SECRET),
            ("TRUSTED_PROXIES", "10.0.0.0/8, not-an-address"),
        ]))
        .unwrap_err();
        assert_eq!(
            bad,
            ConfigError::Invalid {
                name: "TRUSTED_PROXIES",
                reason: "must list IP addresses or CIDR ranges"
            }
        );
    }

    #[test]
    fn missing_and_short_values_are_named_not_echoed() {
        assert_eq!(
            Config::from_lookup(env(&[])).unwrap_err(),
            ConfigError::Missing("BETTER_AUTH_SECRET")
        );
        let short = Config::from_lookup(env(&[
            ("BETTER_AUTH_SECRET", "short"),
            ("DATABASE_URL", "x"),
        ]))
        .unwrap_err();
        assert!(!short.to_string().contains("short"));
        assert_eq!(
            Config::from_lookup(env(&[("BETTER_AUTH_SECRET", SECRET)])).unwrap_err(),
            ConfigError::Missing("DATABASE_URL")
        );
    }

    #[test]
    fn bad_bind_and_pool_sizes_are_refused() {
        let base = [
            ("BETTER_AUTH_SECRET", SECRET),
            ("DATABASE_URL", "postgres://x"),
        ];
        let with = |extra: (&'static str, &'static str)| {
            let mut all = base.to_vec();
            all.push(extra);
            move |name: &str| {
                all.iter()
                    .find(|(k, _)| *k == name)
                    .map(|(_, v)| (*v).to_owned())
            }
        };
        assert!(Config::from_lookup(with(("SLATEPENCIL_API_BIND", "nope"))).is_err());
        assert!(Config::from_lookup(with(("DB_MAX_CONNECTIONS", "0"))).is_err());
        assert!(Config::from_lookup(with(("DB_MAX_CONNECTIONS", "201"))).is_err());
        let ok = Config::from_lookup(with(("SLATEPENCIL_SECURE_COOKIES", "true"))).unwrap();
        assert!(ok.secure_cookies);
        assert_eq!(ok.db_max_connections, 16);
    }
}
