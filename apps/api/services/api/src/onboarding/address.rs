//! Whether a logo's address is one the web would accept: the legacy asked `URL.canParse`.
//!
//! Only `http` and `https` addresses get here, so this follows the WHATWG URL standard's rules for
//! those schemes as far as they decide whether an address parses: slashes after the scheme are
//! skipped, tabs and line breaks are dropped, the host may not hold a forbidden character (after
//! percent-decoding), a host that ends in a number must be a valid IPv4 address, a bracketed host
//! must be a valid IPv6 address, and a port is up to five digits that make at most 65535. The path,
//! the query and the fragment are never refused.
//!
//! # Differs from the legacy
//!
//! A host with non-ASCII letters is taken as it stands; the standard's IDNA mapping could still
//! refuse a few such names.

use std::{net::Ipv6Addr, str::FromStr};

/// Characters a host may not hold once it is percent-decoded.
fn forbidden_in_host(c: char) -> bool {
    c <= '\u{1f}'
        || c == '\u{7f}'
        || matches!(
            c,
            ' ' | '#' | '%' | '/' | ':' | '<' | '>' | '?' | '@' | '[' | '\\' | ']' | '^' | '|'
        )
}

fn percent_decoded(host: &str) -> Option<String> {
    let bytes = host.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while let Some(&b) = bytes.get(i) {
        let pair = bytes
            .get(i + 1..i + 3)
            .and_then(|p| std::str::from_utf8(p).ok())
            .and_then(|p| u8::from_str_radix(p, 16).ok());
        if let (b'%', Some(byte)) = (b, pair) {
            out.push(byte);
            i += 3;
        } else {
            out.push(b);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// One part of an IPv4 address: decimal, `0x` hexadecimal or leading-zero octal.
fn ipv4_number(part: &str) -> Option<u64> {
    if part.is_empty() {
        return None;
    }
    let (digits, radix) =
        if let Some(hex) = part.strip_prefix("0x").or_else(|| part.strip_prefix("0X")) {
            (hex, 16)
        } else if part.len() > 1 && part.starts_with('0') {
            (part.get(1..)?, 8)
        } else {
            (part, 10)
        };
    if digits.is_empty() {
        return Some(0);
    }
    if !digits.chars().all(|c| c.is_digit(radix)) {
        return None;
    }
    // A number too big for 64 bits is too big for any part of an address.
    Some(u64::from_str_radix(digits, radix).unwrap_or(u64::MAX))
}

/// Whether the host's last label is a number, so that the host has to be an IPv4 address.
fn ends_in_a_number(host: &str) -> bool {
    let mut parts: Vec<&str> = host.split('.').collect();
    if parts.last() == Some(&"") {
        if parts.len() == 1 {
            return false;
        }
        parts.pop();
    }
    parts.last().is_some_and(|last| {
        !last.is_empty()
            && (last.chars().all(|c| c.is_ascii_digit()) || ipv4_number(last).is_some())
    })
}

fn is_ipv4(host: &str) -> bool {
    let mut parts: Vec<&str> = host.split('.').collect();
    if parts.last() == Some(&"") && parts.len() > 1 {
        parts.pop();
    }
    if parts.len() > 4 {
        return false;
    }
    let Some(numbers) = parts
        .iter()
        .map(|part| ipv4_number(part))
        .collect::<Option<Vec<u64>>>()
    else {
        return false;
    };
    let Some((last, leading)) = numbers.split_last() else {
        return false;
    };
    let room = 256_u64.pow(u32::try_from(5 - numbers.len()).unwrap_or(1));
    leading.iter().all(|n| *n <= 255) && *last < room
}

fn host_is_valid(host: &str) -> bool {
    if let Some(inner) = host.strip_prefix('[') {
        return inner
            .strip_suffix(']')
            .is_some_and(|literal| Ipv6Addr::from_str(literal).is_ok());
    }
    let Some(decoded) = percent_decoded(host) else {
        return false;
    };
    if decoded.is_empty() || decoded.chars().any(forbidden_in_host) {
        return false;
    }
    !ends_in_a_number(&decoded) || is_ipv4(&decoded)
}

fn port_is_valid(port: &str) -> bool {
    let digits = port.trim_start_matches('0');
    port.bytes().all(|b| b.is_ascii_digit())
        && (digits.is_empty() || digits.parse::<u32>().is_ok_and(|n| n <= 65535))
}

/// Whether `value` is an `http` or `https` address that `URL.canParse` would take.
pub(super) fn can_parse_web_address(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    let Some(rest) = lower
        .strip_prefix("http://")
        .or_else(|| lower.strip_prefix("https://"))
    else {
        return false;
    };
    let rest: String = rest
        .chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .collect();
    let rest = rest.trim_start_matches(['/', '\\']);
    let authority = rest.split(['/', '\\', '?', '#']).next().unwrap_or_default();
    let host_port = authority.rsplit('@').next().unwrap_or_default();
    let (host, port) = if host_port.starts_with('[') {
        match host_port.find(']') {
            Some(end) => {
                let (host, after) = host_port.split_at(end + 1);
                match after {
                    "" => (host, ""),
                    _ => match after.strip_prefix(':') {
                        Some(port) => (host, port),
                        None => return false,
                    },
                }
            }
            None => return false,
        }
    } else {
        host_port.split_once(':').unwrap_or((host_port, ""))
    };
    host_is_valid(host) && port_is_valid(port)
}

#[cfg(test)]
mod tests {
    use super::can_parse_web_address;

    /// What `URL.canParse` answered for each (Node 24), after the legacy's own `^https?://` test.
    const NODE: &[(&str, bool)] = &[
        ("https://example.com", true),
        ("http://localhost:3000/x.png", true),
        ("https://", false),
        ("http://", false),
        ("https:///x", true),
        ("https://exa mple.com", false),
        ("https://example.com:99999/x", false),
        ("https://example.com:65535/x", true),
        ("https://example.com:65536/x", false),
        ("https://example.com:abc", false),
        ("https://example.com:/x", true),
        ("https://[::1]/x.png", true),
        ("https://[::1/x", false),
        ("https://a%b.com", false),
        ("https://user:pw@host/", true),
        ("https://@host/", true),
        ("https://user@/", false),
        ("https://1.2.3.256/", false),
        ("https://1.2.3.4/", true),
        ("https://999999999999/", false),
        ("https://example.com/a b", true),
        ("HTTPS://EXAMPLE.COM/x", true),
        ("https://exa<mple.com", false),
        ("https://exa>mple.com", false),
        ("https://-.com", true),
        ("http://.", true),
        ("https://a..b", true),
        ("https://exa^mple.com", false),
        ("https://exa|mple.com", false),
        ("https://exa\\mple.com", true),
        ("https://example.com?x=1", true),
        ("https://example.com#x", true),
        ("https://exa#mple.com", true),
        ("https://exa?mple.com", true),
        ("https://exa[mple.com", false),
        ("https://exa]mple.com", false),
        ("https://ex:ample.com", false),
        ("https://ex@ample.com", true),
        ("https://0x7f.1/", true),
        ("https://\u{e9}xample.com/", true),
        ("https://\u{1f600}.com/", true),
        ("https://exa\tmple.com", true),
        ("https://exa\nmple.com", true),
        ("http://example.com:0080/", true),
        ("https://%41.com", true),
        ("https://a.b.c.d.e", true),
        ("https://example.com.", true),
        ("https://-", true),
        ("https://_underscore.com/", true),
        ("https://a_b.com/x", true),
        ("https://::1/", false),
        ("https://[::1]:80/x", true),
        ("https://[zz]/x", false),
        ("https://localhost", true),
        ("http://x", true),
        ("https://exa$mple.com", true),
        ("https://exa!mple.com", true),
        ("https://exa*mple.com", true),
        ("https://exa mple", false),
        ("https://example.com:80:80/", false),
    ];

    #[test]
    fn it_answers_as_the_url_parser_of_the_runtime_did() {
        let wrong: Vec<&str> = NODE
            .iter()
            .filter(|(address, parses)| can_parse_web_address(address) != *parses)
            .map(|(address, _)| *address)
            .collect();
        assert_eq!(wrong, Vec::<&str>::new());
    }

    #[test]
    fn only_http_and_https_addresses_qualify() {
        for no in [
            "javascript:alert(1)",
            "ftp://example.com/x",
            "//example.com",
            "example.com",
            "",
            "memory://assets/x.png",
            " https://example.com",
        ] {
            assert!(!can_parse_web_address(no), "{no}");
        }
    }
}
