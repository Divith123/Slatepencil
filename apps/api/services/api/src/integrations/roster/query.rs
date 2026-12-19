//! The query string as `URLSearchParams` reads and writes it, and the link to the next page.

use std::fmt::Write as _;

use axum::http::Uri;

use super::resource::Resource;
use crate::integrations::env::Settings;

/// `application/x-www-form-urlencoded`, read as `URLSearchParams` reads it (leniently).
fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while let Some(&b) = bytes.get(i) {
        let hex = |n: usize| {
            bytes
                .get(n..n + 2)
                .and_then(|h| std::str::from_utf8(h).ok())
                .and_then(|h| u8::from_str_radix(h, 16).ok())
        };
        match b {
            b'+' => out.push(b' '),
            b'%' if hex(i + 1).is_some() => {
                out.extend(hex(i + 1));
                i += 2;
            }
            other => out.push(other),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// As `URLSearchParams` writes a value.
fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for b in text.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'*' | b'-' | b'.' | b'_' => {
                out.push(char::from(b));
            }
            b' ' => out.push('+'),
            other => {
                let _ = write!(out, "%{other:02X}");
            }
        }
    }
    out
}

pub(super) fn pairs(uri: &Uri) -> Vec<(String, String)> {
    uri.query()
        .unwrap_or_default()
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            (decode(k), decode(v))
        })
        .collect()
}

/// `url.searchParams.set(name, value)`: the first mention takes the value and the rest go.
fn set(pairs: &mut Vec<(String, String)>, name: &str, value: String) {
    let mut seen = false;
    pairs.retain_mut(|(k, v)| {
        if k != name {
            return true;
        }
        if seen {
            return false;
        }
        seen = true;
        v.clone_from(&value);
        true
    });
    if !seen {
        pairs.push((name.to_owned(), value));
    }
}

pub(super) fn next_link(
    resource: Resource,
    uri: &Uri,
    shown: usize,
    offset: i64,
    limit: i64,
    total: i64,
) -> Option<String> {
    let next = offset + i64::try_from(shown).unwrap_or(0);
    if shown == 0 || next >= total {
        return None;
    }
    let mut query = pairs(uri);
    set(&mut query, "limit", limit.to_string());
    set(&mut query, "offset", next.to_string());
    let search: Vec<String> = query
        .iter()
        .map(|(k, v)| format!("{}={}", encode(k), encode(v)))
        .collect();
    Some(format!(
        "{}/{}?{}",
        Settings::from_env().roster_base(),
        resource.path(),
        search.join("&")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_query_is_read_and_written_as_a_browser_does() {
        let uri: Uri = "/x?filter=status%3D%27active%27&limit=5&limit=7&q=a+b"
            .parse()
            .unwrap();
        let mut query = pairs(&uri);
        assert_eq!(
            query[0],
            ("filter".to_owned(), "status='active'".to_owned())
        );
        set(&mut query, "limit", "10".to_owned());
        set(&mut query, "offset", "20".to_owned());
        let names: Vec<&str> = query.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(names, ["filter", "limit", "q", "offset"]);
        assert_eq!(encode("status='active' a/b"), "status%3D%27active%27+a%2Fb");
    }
}
