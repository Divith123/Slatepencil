//! The three ways JavaScript turned text into bytes and back that the legacy relied on:
//! `encodeURIComponent`, `decodeURIComponent` and `Buffer.from(text, "base64")`.

use std::fmt::Write;

/// `encodeURIComponent`: everything except letters, digits and `-_.!~*'()` becomes `%XX` bytes of
/// its UTF-8.
///
/// ```
/// use domain_institution::files::encode_uri_component;
///
/// assert_eq!(encode_uri_component("a b/ü"), "a%20b%2F%C3%BC");
/// assert_eq!(encode_uri_component("it's (ok)!"), "it's%20(ok)!");
/// ```
#[must_use]
pub fn encode_uri_component(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// `decodeURIComponent`: `%XX` pairs become bytes and the result must be UTF-8.
///
/// ```
/// use domain_institution::files::decode_uri_component;
///
/// assert_eq!(decode_uri_component("a%20b%C3%BC").as_deref(), Some("a bü"));
/// assert_eq!(decode_uri_component("%E0%A4%A"), None);
/// assert_eq!(decode_uri_component("100%"), None);
/// assert_eq!(decode_uri_component("%FF"), None);
/// ```
#[must_use]
pub fn decode_uri_component(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        if byte == b'%' {
            let pair = bytes.get(at + 1..at + 3)?;
            let hex = std::str::from_utf8(pair).ok()?;
            if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return None;
            }
            out.push(u8::from_str_radix(hex, 16).ok()?);
            at += 3;
        } else {
            out.push(byte);
            at += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// The value of one base64 character in either alphabet, as Node reads them.
const fn sextet(c: u8) -> Option<u32> {
    Some(match c {
        b'A'..=b'Z' => c as u32 - 'A' as u32,
        b'a'..=b'z' => c as u32 - 'a' as u32 + 26,
        b'0'..=b'9' => c as u32 - '0' as u32 + 52,
        b'+' | b'-' => 62,
        b'/' | b'_' => 63,
        _ => return None,
    })
}

/// `Buffer.from(text, "base64")`: both alphabets are read, anything else is skipped, the first `=`
/// ends the data, and a last group of two or three characters still gives its one or two bytes.
/// Node reads each UTF-16 unit by its low byte, so `Ł` (U+0141) counts as `A` and `Ľ` (U+013D) as
/// the `=` that ends the data.
///
/// ```
/// use domain_institution::files::node_base64;
///
/// assert_eq!(node_base64("aGVsbG8="), b"hello");
/// assert_eq!(node_base64("aGV sbG8"), b"hello");
/// assert_eq!(node_base64("aGVsbG8=aGVsbG8="), b"hello");
/// assert_eq!(node_base64("a"), b"");
/// assert_eq!(node_base64("QUJD\u{13d}QUJD"), b"ABC");
/// ```
#[must_use]
pub fn node_base64(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() / 4 * 3 + 3);
    let (mut bits, mut have) = (0u32, 0u32);
    for unit in text.encode_utf16() {
        let c = unit.to_le_bytes()[0];
        if c == b'=' {
            break;
        }
        let Some(value) = sextet(c) else { continue };
        bits = (bits << 6) | value;
        have += 6;
        if have >= 8 {
            have -= 8;
            out.push(((bits >> have) & 0xff) as u8);
            bits &= (1 << have) - 1;
        }
    }
    out
}
