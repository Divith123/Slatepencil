//! Fixture files written by the TypeScript generators.

use std::path::PathBuf;

use serde::Deserialize;
use serde_json::Value;

/// One deterministic case: the legacy ran `input` and produced `output`.
#[derive(Debug, Clone, Deserialize)]
pub struct Case {
    /// The PRNG seed that generated `input`.
    pub seed: u64,
    /// Arguments handed to the legacy function.
    pub input: Value,
    /// What the legacy function returned.
    pub output: Value,
}

/// A whole fixture file.
#[derive(Debug, Clone, Deserialize)]
pub struct Fixture {
    /// Name of the legacy function or rule set.
    pub module: String,
    /// Where the legacy implementation lives, for the reader.
    pub legacy: String,
    /// The cases, in seed order.
    pub cases: Vec<Case>,
}

/// Why a fixture could not be loaded.
#[derive(Debug, thiserror::Error)]
pub enum FixtureError {
    /// The file is missing; run `pnpm --filter api run parity:gen` first.
    #[error(
        "cannot read {path}: {source}. Run `pnpm --filter api run parity:gen` to write the fixtures."
    )]
    Read {
        /// The path tried.
        path: PathBuf,
        /// The I/O failure.
        source: std::io::Error,
    },
    /// The file is not the expected JSON.
    #[error("cannot parse {path}: {source}")]
    Parse {
        /// The path tried.
        path: PathBuf,
        /// The parse failure.
        source: serde_json::Error,
    },
}

impl Fixture {
    /// Loads `parity/fixtures/<name>.json` from the repository root.
    ///
    /// The directory is `PARITY_FIXTURES` when set, otherwise two levels above the crate under test.
    ///
    /// # Errors
    ///
    /// [`FixtureError`] when the file is missing or malformed.
    pub fn load(name: &str) -> Result<Self, FixtureError> {
        let dir = std::env::var_os("PARITY_FIXTURES").map_or_else(
            || {
                let manifest = std::env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default();
                PathBuf::from(manifest).join("../../parity/fixtures")
            },
            PathBuf::from,
        );
        Self::from_path(dir.join(format!("{name}.json")))
    }

    /// Loads a fixture from an explicit path.
    ///
    /// # Errors
    ///
    /// [`FixtureError`] when the file is missing or malformed.
    pub fn from_path(path: PathBuf) -> Result<Self, FixtureError> {
        let text = std::fs::read_to_string(&path).map_err(|source| FixtureError::Read {
            path: path.clone(),
            source,
        })?;
        serde_json::from_str(&text).map_err(|source| FixtureError::Parse { path, source })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fixture_loads_from_a_path_and_missing_or_broken_ones_say_so() {
        let dir = tempfile::tempdir().unwrap();
        let good = dir.path().join("good.json");
        std::fs::write(
            &good,
            r#"{"module":"m","legacy":"l","cases":[{"seed":1,"input":{"a":1},"output":2}]}"#,
        )
        .unwrap();
        let fixture = Fixture::from_path(good).unwrap();
        assert_eq!(
            (
                fixture.module.as_str(),
                fixture.cases.len(),
                fixture.cases[0].seed
            ),
            ("m", 1, 1)
        );

        let missing = Fixture::from_path(dir.path().join("absent.json")).unwrap_err();
        assert!(
            matches!(missing, FixtureError::Read { .. })
                && missing.to_string().contains("parity:gen")
        );

        let broken = dir.path().join("broken.json");
        std::fs::write(&broken, "{nope").unwrap();
        assert!(matches!(
            Fixture::from_path(broken).unwrap_err(),
            FixtureError::Parse { .. }
        ));
        assert!(Fixture::load("a_fixture_that_was_never_generated").is_err());
    }
}
