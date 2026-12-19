//! What the integrations pages need to know about where the API runs. The sign-in library's
//! address and whether this is production are read from the same environment variables the legacy
//! API read them from.

/// Where the API lives and how strict it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Settings {
    /// The public address, without a trailing slash (`BETTER_AUTH_URL`).
    pub base_url: String,
    /// Whether this is a production server (`NODE_ENV=production`): plain `http://` webhook
    /// addresses and private networks are then refused.
    pub production: bool,
}

impl Settings {
    /// Reads the settings through `get`, so tests need not touch the process environment.
    pub(crate) fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Self {
        Self {
            base_url: get("BETTER_AUTH_URL")
                .unwrap_or_default()
                .trim_end_matches('/')
                .to_owned(),
            production: get("NODE_ENV").is_some_and(|v| v == "production"),
        }
    }

    /// Reads the process environment.
    pub(crate) fn from_env() -> Self {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    /// The `OneRoster` API's address, as the legacy API told systems to reach it.
    pub(crate) fn roster_base(&self) -> String {
        format!("{}/api/ims/oneroster/rostering/v1p2", self.base_url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_address_loses_its_slash_and_only_production_is_strict() {
        let get = |name: &str| match name {
            "BETTER_AUTH_URL" => Some("https://app.example/".to_owned()),
            "NODE_ENV" => Some("production".to_owned()),
            _ => None,
        };
        let settings = Settings::from_lookup(get);
        assert!(settings.production);
        assert_eq!(
            settings.roster_base(),
            "https://app.example/api/ims/oneroster/rostering/v1p2"
        );
        assert!(!Settings::from_lookup(|_| None).production);
    }
}
