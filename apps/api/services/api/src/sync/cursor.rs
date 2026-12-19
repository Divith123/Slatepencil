//! The cursors and page tokens of the sync API.
//!
//! A cursor is signed text that says which institution, person and view it was issued for, the
//! position it stands at and the authority fingerprint that held when it was issued. It is
//! checked on every use: one issued for another person, view or institution, one that has expired,
//! and one whose authority has changed since (a guardian link ended, a role changed) all come back
//! as `cursor_invalid`, which tells the device to start again and purge what it holds. It is never
//! a raw id or sequence number, so possessing one proves nothing about access.

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

/// A cursor lives this long; an older one means the device has been away and starts again.
pub(super) const LIFETIME_SECONDS: i64 = 7 * 24 * 60 * 60;

const LABEL: &[u8] = b"slatepencil.sync.cursor.v1\0";

/// What a cursor binds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Cursor {
    /// The institution.
    pub(super) w: String,
    /// The person.
    pub(super) s: String,
    /// The view.
    pub(super) v: String,
    /// The authority fingerprint when it was issued.
    pub(super) e: String,
    /// The position in the change log.
    pub(super) q: i64,
    /// The offset into a bootstrap, for page tokens; zero in a change cursor.
    pub(super) o: i64,
    /// When it stops being accepted (Unix seconds).
    pub(super) x: i64,
}

/// Why a cursor was refused.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Refused {
    /// Not text this service signed, or altered.
    Unreadable,
    /// Issued for someone or something else.
    NotForYou,
    /// Past its time.
    Expired,
    /// The caller's authority is not what it was.
    AuthorityChanged,
}

fn mac(secret: &str) -> Option<Hmac<Sha256>> {
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(secret.as_bytes()).ok()?;
    mac.update(LABEL);
    Some(mac)
}

impl Cursor {
    /// The signed text.
    pub(super) fn seal(&self, secret: &str) -> Option<String> {
        let body = URL_SAFE_NO_PAD.encode(serde_json::to_vec(self).ok()?);
        let mut signer = mac(secret)?;
        signer.update(body.as_bytes());
        let tag = URL_SAFE_NO_PAD.encode(signer.finalize().into_bytes());
        Some(format!("{body}.{tag}"))
    }

    /// Reads signed text and checks it was issued for this institution, person and view, is
    /// current and was issued under the authority the caller holds now.
    pub(super) fn open(
        text: &str,
        secret: &str,
        now: i64,
        for_whom: (&str, &str, &str),
        authority: &str,
    ) -> Result<Self, Refused> {
        let (body, tag) = text.split_once('.').ok_or(Refused::Unreadable)?;
        let tag = URL_SAFE_NO_PAD
            .decode(tag)
            .map_err(|_| Refused::Unreadable)?;
        let mut verifier = mac(secret).ok_or(Refused::Unreadable)?;
        verifier.update(body.as_bytes());
        verifier
            .verify_slice(&tag)
            .map_err(|_| Refused::Unreadable)?;
        let bytes = URL_SAFE_NO_PAD
            .decode(body)
            .map_err(|_| Refused::Unreadable)?;
        let cursor: Self = serde_json::from_slice(&bytes).map_err(|_| Refused::Unreadable)?;
        let (workspace, subject, view) = for_whom;
        if cursor.w != workspace || cursor.s != subject || cursor.v != view {
            return Err(Refused::NotForYou);
        }
        if cursor.x < now {
            return Err(Refused::Expired);
        }
        if cursor.e != authority {
            return Err(Refused::AuthorityChanged);
        }
        Ok(cursor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "synthetic-test-secret-0123456789abcdef";

    fn cursor() -> Cursor {
        Cursor {
            w: "w1".into(),
            s: "u1".into(),
            v: "notices".into(),
            e: "auth-a".into(),
            q: 41,
            o: 0,
            x: 1_000,
        }
    }

    #[test]
    fn a_cursor_opens_for_the_one_it_was_issued_to() {
        let sealed = cursor().seal(SECRET).expect("seal");
        assert_eq!(
            Cursor::open(&sealed, SECRET, 10, ("w1", "u1", "notices"), "auth-a"),
            Ok(cursor())
        );
    }

    #[test]
    fn another_person_view_or_institution_is_refused() {
        let sealed = cursor().seal(SECRET).expect("seal");
        for whom in [
            ("w2", "u1", "notices"),
            ("w1", "u2", "notices"),
            ("w1", "u1", "other"),
        ] {
            assert_eq!(
                Cursor::open(&sealed, SECRET, 10, whom, "auth-a"),
                Err(Refused::NotForYou)
            );
        }
    }

    #[test]
    fn expiry_and_a_changed_authority_end_a_cursor() {
        let sealed = cursor().seal(SECRET).expect("seal");
        let whom = ("w1", "u1", "notices");
        assert_eq!(
            Cursor::open(&sealed, SECRET, 1_001, whom, "auth-a"),
            Err(Refused::Expired)
        );
        assert_eq!(
            Cursor::open(&sealed, SECRET, 10, whom, "auth-b"),
            Err(Refused::AuthorityChanged)
        );
    }

    #[test]
    fn tampering_and_another_secret_are_unreadable() {
        let sealed = cursor().seal(SECRET).expect("seal");
        let whom = ("w1", "u1", "notices");
        assert_eq!(
            Cursor::open(
                &sealed,
                "another-secret-0123456789abcdef-x",
                10,
                whom,
                "auth-a"
            ),
            Err(Refused::Unreadable)
        );
        let (body, tag) = sealed.split_once('.').expect("parts");
        let mut forged = serde_json::to_vec(&Cursor { q: 0, ..cursor() }).expect("json");
        forged.push(b' ');
        let swapped = format!("{}.{tag}", URL_SAFE_NO_PAD.encode(forged));
        assert_eq!(
            Cursor::open(&swapped, SECRET, 10, whom, "auth-a"),
            Err(Refused::Unreadable)
        );
        assert_eq!(
            Cursor::open("garbage", SECRET, 10, whom, "auth-a"),
            Err(Refused::Unreadable)
        );
        let _ = body;
    }
}
