//! The sign-in cookie, read the way the legacy sign-in library writes it.
//!
//! better-auth sets `better-auth.session_token` (with a `__Secure-` prefix over HTTPS) to
//! `encodeURIComponent("<token>.<base64 HMAC-SHA256(secret, token)>")`. Reading it means checking
//! that signature with the shared secret; whether the token is a live session is then a database
//! question the API asks.
//!
//! Sign-in itself (passwords, one-time codes, passkeys, SSO) stays with the existing library for
//! now; this crate only recognises what it issued.
//!
//! ```
//! use authz::cookie::{cookie_name, session_token};
//!
//! assert_eq!(cookie_name(false), "better-auth.session_token");
//! assert_eq!(cookie_name(true), "__Secure-better-auth.session_token");
//! assert_eq!(session_token("a=b; other=1", "secret", false), None);
//! ```

use base64::{Engine, engine::general_purpose::STANDARD};
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

/// The name of the session cookie. `secure` is true when the API serves HTTPS, which is when
/// better-auth adds the `__Secure-` prefix.
#[must_use]
pub const fn cookie_name(secure: bool) -> &'static str {
    if secure {
        "__Secure-better-auth.session_token"
    } else {
        "better-auth.session_token"
    }
}

/// `decodeURIComponent` that gives the text back unchanged when it is malformed, as the legacy
/// `tryDecode` does.
fn try_decode(text: &str) -> String {
    if !text.contains('%') {
        return text.to_owned();
    }
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while let Some(&byte) = bytes.get(i) {
        if byte == b'%' {
            let hex = bytes
                .get(i + 1..i + 3)
                .and_then(|h| std::str::from_utf8(h).ok());
            match hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                Some(decoded) if hex.is_some_and(|h| h.bytes().all(|b| b.is_ascii_hexdigit())) => {
                    out.push(decoded);
                    i += 3;
                }
                _ => return text.to_owned(),
            }
        } else {
            out.push(byte);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| text.to_owned())
}

/// The value of cookie `name` in a `Cookie` header: the first of that name, quotes removed and
/// percent-escapes decoded, read the way the legacy cookie parser (`better-call`'s
/// `parseCookies`) does, including how it steps over a fragment with a `;` before its `=`.
fn cookie_value(header: &str, name: &str) -> Option<String> {
    let mut index = 0;
    while index < header.len() {
        let eq = index + header.get(index..)?.find('=')?;
        let end = match header.get(index..).and_then(|rest| rest.find(';')) {
            None => header.len(),
            Some(offset) if index + offset < eq => {
                index = header.get(..eq)?.rfind(';').map_or(0, |p| p + 1);
                continue;
            }
            Some(offset) => index + offset,
        };
        if header.get(index..eq)?.trim() == name {
            let value = header.get(eq + 1..end)?.trim();
            let unquoted = match value.strip_prefix('"') {
                Some(rest) => rest.get(..rest.len().saturating_sub(1)).unwrap_or_default(),
                None => value,
            };
            return Some(try_decode(unquoted));
        }
        index = end + 1;
    }
    None
}

/// The session token inside a signed session cookie, or `None` when there is no such cookie or its
/// signature does not match `secret`.
///
/// The signature is checked in constant time.
#[must_use]
pub fn session_token(cookie_header: &str, secret: &str, secure: bool) -> Option<String> {
    let value = cookie_value(cookie_header, cookie_name(secure))?;
    let dot = value.rfind('.').filter(|&d| d >= 1)?;
    let (token, signature) = (value.get(..dot)?, value.get(dot + 1..)?);
    if signature.len() != 44 || !signature.ends_with('=') {
        return None;
    }
    let expected = STANDARD.decode(signature).ok()?;
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).ok()?;
    mac.update(token.as_bytes());
    mac.verify_slice(&expected).ok()?;
    Some(token.to_owned())
}

/// Signs a token the way better-auth does and URL-encodes it: the value of a session cookie.
///
/// The API never issues sessions; this exists so tests can sign in without the legacy process.
#[must_use]
pub fn sign_token(token: &str, secret: &str) -> Option<String> {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).ok()?;
    mac.update(token.as_bytes());
    let signature = STANDARD.encode(mac.finalize().into_bytes());
    Some(encode_component(&format!("{token}.{signature}")))
}

/// `encodeURIComponent`: everything but `A-Z a-z 0-9 - _ . ! ~ * ' ( )` is percent-encoded.
fn encode_component(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push('%');
            out.extend([byte >> 4, byte & 15].map(|nibble| {
                char::from_digit(u32::from(nibble), 16).map_or('0', |c| c.to_ascii_uppercase())
            }));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "test-secret-0123456789";

    fn header(token: &str) -> String {
        format!(
            "theme=dark; {}={}",
            cookie_name(false),
            sign_token(token, SECRET).unwrap()
        )
    }

    #[test]
    fn a_cookie_we_signed_is_read_back() {
        assert_eq!(
            session_token(&header("tok123"), SECRET, false).as_deref(),
            Some("tok123")
        );
    }

    #[test]
    fn the_wrong_secret_or_a_tampered_token_is_refused() {
        assert_eq!(
            session_token(&header("tok123"), "another-secret", false),
            None
        );
        let tampered = header("tok123").replace("tok123", "tok124");
        assert_eq!(session_token(&tampered, SECRET, false), None);
    }

    #[test]
    fn the_secure_prefix_is_a_different_cookie() {
        assert_eq!(session_token(&header("t"), SECRET, true), None);
    }

    #[test]
    fn quotes_and_stray_fragments_are_tolerated_as_the_legacy_parser_does() {
        let value = sign_token("tok", SECRET).unwrap();
        let quoted = format!("junk;x; {}=\"{}\"", cookie_name(false), value);
        assert_eq!(
            session_token(&quoted, SECRET, false).as_deref(),
            Some("tok")
        );
    }

    #[test]
    fn malformed_escapes_are_left_alone_and_fail_the_signature() {
        let bad = format!(
            "{}=tok%zz.AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            cookie_name(false)
        );
        assert_eq!(session_token(&bad, SECRET, false), None);
    }

    #[test]
    fn short_or_unpadded_signatures_never_reach_the_hmac() {
        for signature in ["", "abc=", "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"] {
            let h = format!("{}=tok.{signature}", cookie_name(false));
            assert_eq!(session_token(&h, SECRET, false), None);
        }
        assert_eq!(session_token("", SECRET, false), None);
        assert_eq!(
            session_token(&format!("{}=.AAAA", cookie_name(false)), SECRET, false),
            None
        );
    }

    #[test]
    fn encoding_matches_encode_uri_component() {
        assert_eq!(encode_component("a b/c=d+e"), "a%20b%2Fc%3Dd%2Be");
        assert_eq!(encode_component("-_.!~*'()"), "-_.!~*'()");
    }
}
