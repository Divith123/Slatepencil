//! A person's signed-in devices, named in words. The browser's description of itself is whatever
//! the client chose to send, so nothing here is trusted: it is only matched against a few known
//! names, and anything else is called by a plain fallback.

use std::{cmp::Ordering, sync::LazyLock};

use domain_core::text::cut_utf16;
use regex::Regex;
use serde::Serialize;

/// A device named from its user-agent line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceName {
    /// `Chrome`, or empty.
    pub browser: String,
    /// `macOS`, or empty.
    pub system: String,
    /// `Chrome on macOS`.
    pub label: String,
}

/// `\b` as JavaScript reads it (ASCII words only), then the pattern.
fn ascii_words(pattern: &str) -> Option<Regex> {
    Regex::new(&pattern.replace(r"\b", r"(?-u:\b)")).ok()
}

static BROWSERS: LazyLock<Vec<(Option<Regex>, &'static str)>> = LazyLock::new(|| {
    vec![
        (ascii_words(r"\b(?:Edg|EdgA|EdgiOS)/"), "Edge"),
        (ascii_words(r"\b(?:OPR|Opera)/"), "Opera"),
        (ascii_words(r"\b(?:CriOS|Chrome)/"), "Chrome"),
        (ascii_words(r"\b(?:FxiOS|Firefox)/"), "Firefox"),
        (ascii_words(r"\bSafari/"), "Safari"),
    ]
});

static SYSTEMS: LazyLock<Vec<(Option<Regex>, &'static str)>> = LazyLock::new(|| {
    vec![
        (ascii_words(r"\b(?:iPhone|iPad|iPod)\b"), "iOS"),
        (ascii_words(r"\bAndroid\b"), "Android"),
        (ascii_words(r"\bWindows\b"), "Windows"),
        (ascii_words(r"\b(?:Macintosh|Mac OS X)\b"), "macOS"),
        (ascii_words(r"\bCrOS\b"), "ChromeOS"),
        (ascii_words(r"\bLinux\b"), "Linux"),
    ]
});

fn first(patterns: &[(Option<Regex>, &'static str)], text: &str) -> String {
    patterns
        .iter()
        .find(|(pattern, _)| pattern.as_ref().is_some_and(|p| p.is_match(text)))
        .map_or_default(|(_, name)| (*name).to_owned())
}

/// Names the browser and system from a user-agent line; an empty or odd one is "An unknown device".
///
/// ```
/// use domain_institution::profile::name_device;
///
/// let chrome = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 Chrome/120.0 Safari/537.36";
/// assert_eq!(name_device(Some(chrome)).label, "Chrome on macOS");
/// assert_eq!(name_device(None).label, "An unknown device");
/// ```
#[must_use]
pub fn name_device(user_agent: Option<&str>) -> DeviceName {
    // A user-agent is a short line; a huge one is not a browser, and is not read.
    let text = cut_utf16(user_agent.unwrap_or_default(), 400);
    let browser = first(&BROWSERS, &text);
    let system = first(&SYSTEMS, &text);
    let label = match (browser.is_empty(), system.is_empty()) {
        (true, true) => "An unknown device".to_owned(),
        (true, false) => format!("A browser on {system}"),
        (false, true) => browser.clone(),
        (false, false) => format!("{browser} on {system}"),
    };
    DeviceName {
        browser,
        system,
        label,
    }
}

/// A signed-in session as the database holds it.
#[derive(Debug, Clone)]
pub struct SessionLike {
    /// The session.
    pub id: String,
    /// What the browser said it was.
    pub user_agent: Option<String>,
    /// The address it came from.
    pub ip_address: Option<String>,
    /// When it began, `toISOString()` form.
    pub created_at: String,
    /// When it was last seen, `toISOString()` form.
    pub updated_at: String,
    /// When it runs out, in milliseconds since the epoch.
    pub expires_at_ms: i64,
}

/// A device as the list shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceDto {
    /// The session, to sign it out by.
    pub id: String,
    /// `Chrome on macOS`.
    pub label: String,
    /// The address it last came from, as the server saw it; empty when the server did not see one.
    pub ip_address: String,
    /// When it signed in.
    pub signed_in_at: String,
    /// When it was last seen.
    pub last_seen_at: String,
    /// Whether it is the device making this request.
    pub current: bool,
}

/// `a.localeCompare(b)` for the text sessions carry: ISO timestamps and the ids a sign-in library
/// draws (letters, digits, `-`, `_`). Digits sort before letters, letters ignore case until
/// everything else is equal and then lower case comes first, and `_` sorts before `-`.
///
/// # Differs from the legacy
///
/// The legacy asks ICU, which orders every script; characters beyond ASCII are ordered by code
/// point after the ASCII ones here.
///
/// ```
/// use std::cmp::Ordering::{Greater, Less};
/// use domain_institution::profile::locale_compare;
///
/// assert_eq!(locale_compare("a1", "A2"), Less);
/// assert_eq!(locale_compare("a", "A"), Less);
/// assert_eq!(locale_compare("9", "a"), Less);
/// assert_eq!(locale_compare("b", "A"), Greater);
/// ```
#[must_use]
pub fn locale_compare(a: &str, b: &str) -> Ordering {
    fn primary(c: char) -> (u8, u32) {
        match c {
            '_' => (0, 0),
            '-' => (0, 1),
            '0'..='9' => (1, u32::from(c) - u32::from('0')),
            'a'..='z' => (2, u32::from(c) - u32::from('a')),
            'A'..='Z' => (2, u32::from(c) - u32::from('A')),
            other => (3, u32::from(other)),
        }
    }
    let first = a.chars().map(primary).cmp(b.chars().map(primary));
    first.then_with(|| {
        // Lower case before upper case at the first letter that differs in case.
        a.chars()
            .zip(b.chars())
            .find(|(x, y)| x != y)
            .map_or(Ordering::Equal, |(x, y)| {
                y.is_ascii_lowercase().cmp(&x.is_ascii_lowercase())
            })
    })
}

/// The signed-in devices as a list: live sessions only, the one in use first, then the most
/// recent.
///
/// ```
/// use domain_institution::profile::{SessionLike, to_devices};
///
/// let session = |id: &str, seen: &str, expires: i64| SessionLike {
///     id: id.into(), user_agent: None, ip_address: None,
///     created_at: "2025-01-01T00:00:00.000Z".into(), updated_at: seen.into(), expires_at_ms: expires,
/// };
/// let list = to_devices(
///     &[session("a", "2025-01-02T00:00:00.000Z", 10), session("b", "2025-01-03T00:00:00.000Z", 10), session("c", "x", 1)],
///     "a",
///     5,
/// );
/// assert_eq!(list.iter().map(|d| d.id.as_str()).collect::<Vec<_>>(), ["a", "b"]);
/// ```
#[must_use]
pub fn to_devices(sessions: &[SessionLike], current_id: &str, now_ms: i64) -> Vec<DeviceDto> {
    let mut devices: Vec<DeviceDto> = sessions
        .iter()
        .filter(|s| s.expires_at_ms > now_ms)
        .map(|s| DeviceDto {
            id: s.id.clone(),
            label: name_device(s.user_agent.as_deref()).label,
            ip_address: s.ip_address.clone().unwrap_or_default(),
            signed_in_at: s.created_at.clone(),
            last_seen_at: s.updated_at.clone(),
            current: s.id == current_id,
        })
        .collect();
    devices.sort_by(|a, b| {
        b.current
            .cmp(&a.current)
            .then_with(|| locale_compare(&b.last_seen_at, &a.last_seen_at))
            .then_with(|| locale_compare(&a.id, &b.id))
    });
    devices
}
