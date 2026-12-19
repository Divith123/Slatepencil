//! What makes an API key or a webhook endpoint fit to save, in the words the screens show, and the
//! counts the integrations page reports. These are the rules of `@repo/shared/integrations`.
//!
//! ```
//! use domain_operations::integrations::rules::{ClientInput, client_problems};
//!
//! let input = ClientInput {
//!     name: "Library sync".into(),
//!     description: String::new(),
//!     scopes: vec!["students.read".into()],
//!     expires_on: None,
//! };
//! assert!(client_problems(&input, "2026-11-06").is_empty());
//! ```

use domain_core::{calendar::add_days, text::is_js_space};

use crate::js::{len as js_len, trim};

/// What a key may be allowed to read.
pub const SCOPES: [&str; 5] = [
    "org.read",
    "classes.read",
    "students.read",
    "guardians.read",
    "staff.read",
];

/// What a webhook may be told about.
pub const EVENTS: [&str; 5] = [
    "student.created",
    "student.updated",
    "student.deleted",
    "payment.recorded",
    "notice.published",
];

/// Sent only when someone asks for a test, to the one endpoint they name.
pub const TEST_EVENT: &str = "webhook.test";

/// The longest name of a key or a webhook.
pub const NAME_MAX: usize = 80;
/// The longest description of a key.
pub const DESCRIPTION_MAX: usize = 300;
/// The longest address of a webhook.
pub const URL_MAX: usize = 500;
/// The most keys an institution has that are not revoked.
pub const CLIENTS_MAX: i64 = 20;
/// The most webhooks an institution has.
pub const WEBHOOKS_MAX: i64 = 10;
/// The days a key may be valid for, at the most.
pub const KEY_DAYS_MAX: i64 = 730;

/// A key as it is written (`ClientInput`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientInput {
    /// What the key is called.
    pub name: String,
    /// What it is for.
    pub description: String,
    /// What it may read.
    pub scopes: Vec<String>,
    /// The last day it works, `YYYY-MM-DD`; `None` for no end.
    pub expires_on: Option<String>,
}

fn is_day_shape(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            _ => c.is_ascii_digit(),
        })
}

fn has_repeat(items: &[String]) -> bool {
    items
        .iter()
        .enumerate()
        .any(|(i, a)| items.iter().take(i).any(|b| a == b))
}

/// What is wrong with an API client, in words; empty when it may be saved.
///
/// ```
/// use domain_operations::integrations::rules::{ClientInput, client_problems};
///
/// let input = ClientInput {
///     name: " ".into(),
///     description: String::new(),
///     scopes: vec![],
///     expires_on: Some("2020-01-01".into()),
/// };
/// assert_eq!(client_problems(&input, "2026-11-06").len(), 3);
/// ```
#[must_use]
pub fn client_problems(input: &ClientInput, today: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let name = trim(&input.name);
    if name.is_empty() {
        problems.push("Give the key a name, such as the system that will use it.".to_owned());
    }
    if js_len(name) > NAME_MAX {
        problems.push(format!("Keep the name under {NAME_MAX} characters."));
    }
    if js_len(&input.description) > DESCRIPTION_MAX {
        problems.push(format!(
            "Keep the description under {DESCRIPTION_MAX} characters."
        ));
    }
    if input.scopes.is_empty() {
        problems.push("Choose what the key may read.".to_owned());
    }
    if input.scopes.iter().any(|s| !SCOPES.contains(&s.as_str())) {
        problems.push("One of those things to read does not exist.".to_owned());
    }
    if has_repeat(&input.scopes) {
        problems.push("The same thing to read is chosen twice.".to_owned());
    }
    if let Some(day) = &input.expires_on {
        if !is_day_shape(day) {
            problems.push("Choose the last day the key works.".to_owned());
        } else if day.as_str() < today {
            problems.push("Choose today or a later day for the key to end.".to_owned());
        } else if add_days(today, KEY_DAYS_MAX).is_some_and(|limit| day.as_str() > limit.as_str()) {
            problems
                .push("A key can last two years at the most. Rotate it before then.".to_owned());
        }
    }
    problems
}

/// A webhook as it is written (`WebhookInput`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebhookInput {
    /// What the endpoint is called.
    pub name: String,
    /// Where events are sent.
    pub url: String,
    /// What it is told about.
    pub events: Vec<String>,
}

/// What is wrong with a webhook, in words; empty when it may be saved. `allow_insecure` lets a
/// plain `http://` address through, which only a development server does.
///
/// ```
/// use domain_operations::integrations::rules::{WebhookInput, webhook_problems};
///
/// let input = WebhookInput {
///     name: "CRM".into(),
///     url: "http://example.com/hook".into(),
///     events: vec!["student.created".into()],
/// };
/// assert_eq!(webhook_problems(&input, false).len(), 1);
/// assert!(webhook_problems(&input, true).is_empty());
/// ```
#[must_use]
pub fn webhook_problems(input: &WebhookInput, allow_insecure: bool) -> Vec<String> {
    let mut problems = Vec::new();
    let name = trim(&input.name);
    if name.is_empty() {
        problems.push("Give the webhook a name, such as the system that receives it.".to_owned());
    }
    if js_len(name) > NAME_MAX {
        problems.push(format!("Keep the name under {NAME_MAX} characters."));
    }
    if input.events.is_empty() {
        problems.push("Choose what it is told about.".to_owned());
    }
    if input.events.iter().any(|e| !EVENTS.contains(&e.as_str())) {
        problems.push("One of those events does not exist.".to_owned());
    }
    if has_repeat(&input.events) {
        problems.push("The same event is chosen twice.".to_owned());
    }
    problems.extend(url_problems(&input.url, allow_insecure));
    problems
}

/// The parts of `scheme://authority rest` the legacy expression found.
fn split_address(text: &str) -> Option<(&str, &str, &str)> {
    let (scheme, after) = text.split_once("://")?;
    let mut chars = scheme.chars();
    let first_ok = chars.next().is_some_and(|c| c.is_ascii_alphabetic());
    if !first_ok || !chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-')) {
        return None;
    }
    if after.chars().any(is_js_space) {
        return None;
    }
    let cut = after.find(['/', '?', '#']).unwrap_or(after.len());
    let (authority, rest) = after.split_at(cut);
    Some((scheme, authority, rest))
}

fn url_problems(text: &str, allow_insecure: bool) -> Vec<String> {
    let trimmed = trim(text);
    if trimmed.is_empty() {
        return vec!["Enter the address it is sent to.".to_owned()];
    }
    if js_len(text) > URL_MAX {
        return vec![format!("Keep the address under {URL_MAX} characters.")];
    }
    let Some((scheme, authority, rest)) = split_address(trimmed).filter(|(_, a, _)| !a.is_empty())
    else {
        return vec!["Enter a full address, such as https://example.com/hooks.".to_owned()];
    };
    let protocol = scheme.to_ascii_lowercase();
    if protocol != "https" && !(allow_insecure && protocol == "http") {
        return vec![
            "The address has to start with https://, so what is sent cannot be read on the way."
                .to_owned(),
        ];
    }
    if authority.contains('@') {
        return vec!["Leave the user name and password out of the address.".to_owned()];
    }
    if rest.contains('#') {
        return vec!["Leave the # part out of the address.".to_owned()];
    }
    Vec::new()
}

/// The host and port of an address, as `URL` reads them: the host in lower case (an IPv6 address in
/// brackets) and the port unless it is the scheme's own.
fn host_parts(url: &str) -> Option<(String, Option<u32>)> {
    let (scheme, authority, _) = split_address(trim(url))?;
    let (host, port) = if let Some(inner) = authority.strip_prefix('[') {
        let (address, tail) = inner.split_once(']')?;
        if address.is_empty()
            || !address
                .chars()
                .all(|c| c.is_ascii_hexdigit() || matches!(c, ':' | '.'))
        {
            return None;
        }
        (
            format!("[{}]", address.to_ascii_lowercase()),
            tail.strip_prefix(':'),
        )
    } else {
        let (name, port) = match authority.split_once(':') {
            Some((name, port)) => (name, Some(port)),
            None => (authority, None),
        };
        let bad = |c: char| {
            c.is_ascii_control()
                || matches!(
                    c,
                    ' ' | '#'
                        | '%'
                        | '/'
                        | ':'
                        | '<'
                        | '>'
                        | '?'
                        | '@'
                        | '['
                        | '\\'
                        | ']'
                        | '^'
                        | '|'
                )
        };
        if name.is_empty() || name.chars().any(bad) {
            return None;
        }
        (name.to_lowercase(), port)
    };
    let port = match port {
        None | Some("") => None,
        Some(digits) if digits.bytes().all(|b| b.is_ascii_digit()) => {
            let number: u32 = digits.parse().ok().filter(|n| *n <= 65_535)?;
            let default = match scheme.to_ascii_lowercase().as_str() {
                "https" => 443,
                "http" => 80,
                _ => 0,
            };
            (number != default).then_some(number)
        }
        Some(_) => return None,
    };
    Some((host, port))
}

/// The host an address is sent to, as the audit trail names it (`URL.host`: the name in lower
/// case, and the port unless it is the scheme's own). `None` when the address has no usable host.
/// The address must already have passed [`webhook_problems`].
///
/// ```
/// use domain_operations::integrations::rules::webhook_host;
///
/// assert_eq!(webhook_host("https://Example.com:443/hooks").as_deref(), Some("example.com"));
/// assert_eq!(webhook_host("http://localhost:8080/x").as_deref(), Some("localhost:8080"));
/// assert_eq!(webhook_host("https://exa<mple.com/").as_deref(), None);
/// ```
#[must_use]
pub fn webhook_host(url: &str) -> Option<String> {
    let (host, port) = host_parts(url)?;
    Some(port.map_or(host.clone(), |p| format!("{host}:{p}")))
}

/// The name or address an address is sent to, without a port or the brackets of an IPv6 address.
///
/// ```
/// use domain_operations::integrations::rules::webhook_hostname;
///
/// assert_eq!(webhook_hostname("https://[::1]:8443/x").as_deref(), Some("::1"));
/// assert_eq!(webhook_hostname("https://Example.com:8443/x").as_deref(), Some("example.com"));
/// ```
#[must_use]
pub fn webhook_hostname(url: &str) -> Option<String> {
    host_parts(url).map(|(host, _)| host.trim_matches(['[', ']']).to_owned())
}

/// The share of finished deliveries that were delivered, as a whole percent; `None` when nothing
/// has finished.
///
/// ```
/// use domain_operations::integrations::rules::success_rate;
///
/// assert_eq!(success_rate(2, 1), Some(67));
/// assert_eq!(success_rate(0, 0), None);
/// ```
#[must_use]
pub fn success_rate(delivered: i64, failed: i64) -> Option<i64> {
    let finished = delivered + failed;
    if finished == 0 {
        return None;
    }
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    let percent = (delivered as f64 / finished as f64 * 100.0).round() as i64;
    Some(percent)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hook(url: &str) -> WebhookInput {
        WebhookInput {
            name: "n".into(),
            url: url.into(),
            events: vec!["student.created".into()],
        }
    }

    #[test]
    fn addresses_are_judged_as_the_legacy_expression_judged_them() {
        let said = |url: &str| webhook_problems(&hook(url), false);
        assert_eq!(said("https://example.com/hooks"), Vec::<String>::new());
        assert_eq!(said(" https://example.com ").len(), 0);
        assert_eq!(
            said("example.com"),
            ["Enter a full address, such as https://example.com/hooks."]
        );
        assert_eq!(
            said("https://"),
            ["Enter a full address, such as https://example.com/hooks."]
        );
        assert_eq!(
            said("https://a b"),
            ["Enter a full address, such as https://example.com/hooks."]
        );
        assert_eq!(said("ftp://example.com").len(), 1);
        assert_eq!(
            said("https://u:p@example.com"),
            ["Leave the user name and password out of the address."]
        );
        assert_eq!(
            said("https://example.com/a#b"),
            ["Leave the # part out of the address."]
        );
        assert_eq!(said("https://example.com?q=@"), Vec::<String>::new());
    }

    #[test]
    fn a_host_is_named_as_the_url_class_names_it() {
        assert_eq!(
            webhook_host("https://[::1]:8443/x").as_deref(),
            Some("[::1]:8443")
        );
        assert_eq!(webhook_host("http://a.test:80/").as_deref(), Some("a.test"));
        assert_eq!(webhook_host("https://a.test:99999/"), None);
        assert_eq!(webhook_host("https://a.test:x/"), None);
    }
}
