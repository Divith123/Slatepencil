//! What the worker reads from its environment, validated before anything runs.

use std::net::SocketAddr;

use domain_operations::mail::link_on;
use observability::Secret;

/// The sender the legacy used when `EMAIL_FROM` was not set.
const DEFAULT_FROM: &str = "Slatepencil <no-reply@slatepencil.byonedot.in>";
/// Where the legacy pointed links when `WEB_URL` was not set.
const DEFAULT_WEB_URL: &str = "http://localhost:3000";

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

/// How the worker sends mail.
#[derive(Debug, Clone)]
pub enum MailDriver {
    /// Sends nothing; writes that a message was due, without its address or words.
    Log,
    /// Posts to the Resend HTTP API.
    Resend {
        /// The API key (`RESEND_API_KEY`).
        api_key: Secret,
        /// The sender (`EMAIL_FROM`).
        from: String,
    },
}

/// Everything the worker reads.
#[derive(Debug, Clone)]
pub struct Config {
    /// The database (`DATABASE_URL`). The role works for every institution at once, so it must be
    /// the owner or hold `BYPASSRLS`: it reads and updates `outbox_event`, the `integration_*`
    /// tables and `message_delivery`, and reads `workspace`, `workspace_member`, `user`,
    /// `student`, `guardian`, `conversation` and `conversation_message`. Every query still names
    /// the workspace of the event it serves.
    pub database_url: Secret,
    /// The secret that sealed the webhook signing secrets (`BETTER_AUTH_SECRET`, at least 32
    /// characters).
    pub seal_secret: Secret,
    /// A name for this worker in the leases (`SLATEPENCIL_WORKER_ID`, default `worker-<pid>`).
    pub worker_id: String,
    /// Whether webhooks may be sent to private addresses (`SLATEPENCIL_ALLOW_INTERNAL_WEBHOOKS`,
    /// default false). For development only.
    pub allow_internal_webhooks: bool,
    /// Where to serve `/metrics` and `/health`, if anywhere (`SLATEPENCIL_WORKER_METRICS_BIND`).
    /// Keep it off the public network.
    pub metrics_bind: Option<SocketAddr>,
    /// The most database connections (`DB_MAX_CONNECTIONS`, default 8).
    pub db_max_connections: u32,
    /// The web app the links in mail point to (`WEB_URL`, reduced to its origin; default
    /// `http://localhost:3000`, which real sending refuses).
    pub web_url: String,
    /// How mail is sent (`SLATEPENCIL_MAIL_DRIVER`: `log`, the default, or `resend`). Real
    /// sending needs the driver named here **and** `RESEND_API_KEY`; the legacy `EMAIL_DRIVER`
    /// is deliberately not read, so a shell that still holds the legacy settings cannot make
    /// this worker send mail. `smtp` is refused: the worker has no SMTP client yet.
    pub mail: MailDriver,
}

impl Config {
    /// Reads and validates the environment through `get`.
    ///
    /// # Errors
    ///
    /// [`ConfigError`] for the first missing or unusable variable.
    ///
    /// ```
    /// use worker::config::Config;
    ///
    /// let env = |name: &str| match name {
    ///     "DATABASE_URL" => Some("postgres://u@localhost/db".to_owned()),
    ///     "BETTER_AUTH_SECRET" => Some("x".repeat(32)),
    ///     _ => None,
    /// };
    /// let config = Config::from_lookup(env, 4242).unwrap();
    /// assert_eq!(config.worker_id, "worker-4242");
    /// assert!(!config.allow_internal_webhooks);
    /// ```
    pub fn from_lookup(
        get: impl Fn(&str) -> Option<String>,
        pid: u32,
    ) -> Result<Self, ConfigError> {
        let required = |name: &'static str| {
            get(name)
                .filter(|v| !v.trim().is_empty())
                .ok_or(ConfigError::Missing(name))
        };
        let seal_secret = required("BETTER_AUTH_SECRET")?;
        if seal_secret.len() < 32 {
            return Err(ConfigError::Invalid {
                name: "BETTER_AUTH_SECRET",
                reason: "must be at least 32 characters",
            });
        }
        let metrics_bind = match get("SLATEPENCIL_WORKER_METRICS_BIND") {
            None => None,
            Some(v) => Some(v.parse().map_err(|_| ConfigError::Invalid {
                name: "SLATEPENCIL_WORKER_METRICS_BIND",
                reason: "not an address like 127.0.0.1:4101",
            })?),
        };
        let db_max_connections = match get("DB_MAX_CONNECTIONS") {
            None => 8,
            Some(v) => v
                .parse::<u32>()
                .ok()
                .filter(|n| (1..=200).contains(n))
                .ok_or(ConfigError::Invalid {
                    name: "DB_MAX_CONNECTIONS",
                    reason: "must be 1 to 200",
                })?,
        };
        let mail = match get("SLATEPENCIL_MAIL_DRIVER").as_deref().map(str::trim) {
            None | Some("" | "log") => MailDriver::Log,
            Some("resend") => {
                // Links in real mail must not point at a development address.
                required("WEB_URL")?;
                MailDriver::Resend {
                    api_key: Secret::new(required("RESEND_API_KEY")?),
                    from: get("EMAIL_FROM")
                        .filter(|v| !v.trim().is_empty())
                        .unwrap_or_else(|| DEFAULT_FROM.to_owned()),
                }
            }
            Some("smtp") => {
                return Err(ConfigError::Invalid {
                    name: "SLATEPENCIL_MAIL_DRIVER",
                    reason: "smtp is not available in the worker yet; use resend or log",
                });
            }
            Some(_) => {
                return Err(ConfigError::Invalid {
                    name: "SLATEPENCIL_MAIL_DRIVER",
                    reason: "must be log or resend",
                });
            }
        };
        let web_url = get("WEB_URL")
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_WEB_URL.to_owned());
        if !(web_url.starts_with("http://") || web_url.starts_with("https://")) {
            return Err(ConfigError::Invalid {
                name: "WEB_URL",
                reason: "must start with http:// or https://",
            });
        }
        Ok(Self {
            database_url: Secret::new(required("DATABASE_URL")?),
            seal_secret: Secret::new(seal_secret),
            worker_id: get("SLATEPENCIL_WORKER_ID")
                .filter(|v| !v.trim().is_empty())
                .unwrap_or_else(|| format!("worker-{pid}")),
            allow_internal_webhooks: get("SLATEPENCIL_ALLOW_INTERNAL_WEBHOOKS")
                .is_some_and(|v| v == "true"),
            metrics_bind,
            db_max_connections,
            web_url: link_on(web_url.trim(), ""),
            mail,
        })
    }

    /// Reads the process environment.
    ///
    /// # Errors
    ///
    /// [`ConfigError`] for the first missing or unusable variable.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|name| std::env::var(name).ok(), std::process::id())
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
    fn a_missing_or_weak_setting_stops_start_up_and_names_the_variable_not_its_value() {
        let secret = "short-secret-value";
        let pairs = [
            ("DATABASE_URL", "postgres://u@h/d"),
            ("BETTER_AUTH_SECRET", secret),
        ];
        let error = Config::from_lookup(env(&pairs), 1).unwrap_err();
        assert_eq!(
            error,
            ConfigError::Invalid {
                name: "BETTER_AUTH_SECRET",
                reason: "must be at least 32 characters"
            }
        );
        assert!(!error.to_string().contains(secret));
        assert_eq!(
            Config::from_lookup(env(&[]), 1).unwrap_err(),
            ConfigError::Missing("BETTER_AUTH_SECRET")
        );
        let long = "s".repeat(32);
        assert_eq!(
            Config::from_lookup(env(&[("BETTER_AUTH_SECRET", &long)]), 1).unwrap_err(),
            ConfigError::Missing("DATABASE_URL")
        );
    }

    #[test]
    fn options_are_read_and_checked() {
        let long = "s".repeat(32);
        let base = [
            ("DATABASE_URL", "postgres://u@h/d"),
            ("BETTER_AUTH_SECRET", long.as_str()),
        ];
        let with = |extra: (&'static str, &'static str)| {
            let mut all = base.to_vec();
            all.push(extra);
            Config::from_lookup(env(&all), 7)
        };
        assert!(
            with(("SLATEPENCIL_ALLOW_INTERNAL_WEBHOOKS", "true"))
                .unwrap()
                .allow_internal_webhooks
        );
        assert!(
            !with(("SLATEPENCIL_ALLOW_INTERNAL_WEBHOOKS", "yes"))
                .unwrap()
                .allow_internal_webhooks,
            "only the word true turns it on"
        );
        assert_eq!(
            with(("SLATEPENCIL_WORKER_METRICS_BIND", "127.0.0.1:4101"))
                .unwrap()
                .metrics_bind
                .unwrap()
                .port(),
            4101
        );
        assert!(with(("SLATEPENCIL_WORKER_METRICS_BIND", "everywhere")).is_err());
        assert!(with(("DB_MAX_CONNECTIONS", "0")).is_err());
        assert_eq!(
            with(("SLATEPENCIL_WORKER_ID", "blue")).unwrap().worker_id,
            "blue"
        );
    }

    #[test]
    fn mail_is_only_sent_when_asked_for_by_name_and_with_a_key() {
        let long = "s".repeat(32);
        let base = [
            ("DATABASE_URL", "postgres://u@h/d"),
            ("BETTER_AUTH_SECRET", long.as_str()),
        ];
        let with = |extra: &[(&'static str, &'static str)]| {
            let mut all = base.to_vec();
            all.extend_from_slice(extra);
            Config::from_lookup(env(&all), 7)
        };
        assert!(matches!(with(&[]).unwrap().mail, MailDriver::Log));
        assert!(
            matches!(
                with(&[("EMAIL_DRIVER", "resend"), ("RESEND_API_KEY", "re_x")])
                    .unwrap()
                    .mail,
                MailDriver::Log
            ),
            "the legacy setting alone never turns real sending on"
        );
        assert_eq!(
            with(&[
                ("SLATEPENCIL_MAIL_DRIVER", "resend"),
                ("WEB_URL", "https://app.example.test"),
            ])
            .unwrap_err(),
            ConfigError::Missing("RESEND_API_KEY")
        );
        assert_eq!(
            with(&[
                ("SLATEPENCIL_MAIL_DRIVER", "resend"),
                ("RESEND_API_KEY", "re_secret"),
            ])
            .unwrap_err(),
            ConfigError::Missing("WEB_URL"),
            "real links need a real address"
        );
        let MailDriver::Resend { from, api_key } = with(&[
            ("SLATEPENCIL_MAIL_DRIVER", "resend"),
            ("RESEND_API_KEY", "re_secret"),
            ("WEB_URL", "https://app.example.test"),
        ])
        .unwrap()
        .mail
        else {
            panic!("resend was asked for");
        };
        assert!(from.starts_with("Slatepencil <"));
        assert!(!format!("{api_key:?}").contains("re_secret"));
        assert!(with(&[("SLATEPENCIL_MAIL_DRIVER", "smtp")]).is_err());
        assert!(with(&[("SLATEPENCIL_MAIL_DRIVER", "carrier-pigeon")]).is_err());
    }

    #[test]
    fn links_point_at_the_origin_of_the_web_app() {
        let long = "s".repeat(32);
        let base = [
            ("DATABASE_URL", "postgres://u@h/d"),
            ("BETTER_AUTH_SECRET", long.as_str()),
        ];
        let url = |value: &'static str| {
            let mut all = base.to_vec();
            all.push(("WEB_URL", value));
            Config::from_lookup(env(&all), 7).map(|c| c.web_url)
        };
        assert_eq!(
            url("https://app.example.test/some/path/").unwrap(),
            "https://app.example.test"
        );
        assert!(url("app.example.test").is_err());
        assert_eq!(
            Config::from_lookup(env(&base), 7).unwrap().web_url,
            "http://localhost:3000"
        );
    }
}
