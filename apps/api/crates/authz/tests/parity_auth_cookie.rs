//! The session cookie `apps/api/auth` issues, read by the Rust verifier.
//!
//! `parity/gen/auth-cookie.ts` boots `apps/api/auth` on a throw-away database, signs a person up,
//! verifies them and signs them in, in development and in production mode, and records the `Cookie`
//! header a browser would send, the secret, and the token stored in the `session` table. The Rust
//! API must read the same token from the same header, and refuse the altered variants.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use authz::cookie::{cookie_name, session_token};
use parity_kit::Fixture;
use serde_json::{Value, json};

const EXACT: f64 = 0.0;

fn text<'a>(input: &'a Value, key: &str) -> &'a str {
    input[key].as_str().unwrap_or_default()
}

#[test]
fn the_cookie_apps_auth_issues_gives_back_its_session_token() {
    parity_kit::run("auth_cookie", EXACT, |input| {
        let secure = input["secure"].as_bool().unwrap_or(false);
        json!(session_token(
            text(input, "cookie"),
            text(input, "secret"),
            secure
        ))
    })
    .unwrap();
}

#[test]
fn the_fixture_holds_accepted_and_refused_cookies_in_both_modes() {
    let fixture = Fixture::load("auth_cookie").unwrap();
    for secure in [false, true] {
        let name = cookie_name(secure);
        let in_mode = |accepted: bool| {
            fixture.cases.iter().any(|case| {
                case.input["secure"].as_bool() == Some(secure)
                    && case.input["cookie"]
                        .as_str()
                        .is_some_and(|c| c.contains(name))
                    && case.output.is_null() != accepted
            })
        };
        assert!(in_mode(true), "no accepted cookie for secure={secure}");
        assert!(in_mode(false), "no refused cookie for secure={secure}");
    }
}
