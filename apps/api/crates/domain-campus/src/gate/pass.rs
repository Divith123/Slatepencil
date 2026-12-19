//! Visitors and their passes, and the kinds of line the gate's log can hold. A pass is for one day
//! and one arrival, and is read however it was typed.

use domain_core::text::is_js_space;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

use super::limits::GATE_LIMITS;

/// Crockford's base 32 without `I`, `L`, `O` and `U`: the letters a pass is written in.
const CODE_ALPHABET: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// Where a planned visit stands.
pub const APPOINTMENT_STATUSES: [&str; 3] = ["expected", "used", "cancelled"];

/// What a supervisor decides about a hold.
pub const HOLD_RESOLUTIONS: [&str; 2] = ["released", "refused"];

/// How a release ended up.
pub const RELEASE_OUTCOMES: [&str; 3] = ["released", "held", "refused"];

/// The kinds of line the gate's log can hold.
pub const GATE_EVENT_KINDS: [&str; 12] = [
    "visit.in",
    "visit.out",
    "pass.issued",
    "pass.used",
    "pass.cancelled",
    "release.released",
    "release.held",
    "release.refused",
    "release.resolved",
    "release.returned",
    "permission.added",
    "permission.revoked",
];

/// `7KQ2-M9XD-…`: a pass in groups of four, the way it is shown. Meant for text written in the
/// pass alphabet.
///
/// ```
/// use domain_campus::gate::format_pass;
///
/// assert_eq!(format_pass("7KQ2M9XD0123"), "7KQ2-M9XD-0123");
/// assert_eq!(format_pass("AB"), "AB");
/// assert_eq!(format_pass(""), "");
/// ```
#[must_use]
pub fn format_pass(code: &str) -> String {
    let letters: Vec<char> = code.chars().collect();
    letters
        .chunks(4)
        .map(|group| group.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("-")
}

/// A pass as someone typed it, made comparable: capitals, no spaces or dashes, and the letters
/// people confuse with digits read as those digits. Anything that cannot be a pass is `None`.
///
/// ```
/// use domain_campus::gate::read_pass;
///
/// assert_eq!(read_pass("7kq2 m9xd-0123").as_deref(), Some("7KQ2M9XD0123"));
/// assert_eq!(read_pass("oiloiloiloil").as_deref(), Some("011011011011"));
/// assert_eq!(read_pass("too short"), None);
/// ```
#[must_use]
pub fn read_pass(input: &str) -> Option<String> {
    let code: String = input
        .to_uppercase()
        .chars()
        .filter(|c| !is_js_space(*c) && *c != '-')
        .map(|c| match c {
            'O' => '0',
            'I' | 'L' => '1',
            other => other,
        })
        .collect();
    (code.encode_utf16().count() == GATE_LIMITS.pass_length
        && code.chars().all(|c| CODE_ALPHABET.contains(c)))
    .then_some(code)
}

/// Whether a pass can be used today, and if not, why, in words for the officer. A pass is for one
/// day and one arrival: used, called off, early and late passes are all refused the same way.
///
/// ```
/// use domain_campus::gate::pass_problem;
///
/// let day = |d: &str| d.to_owned();
/// assert_eq!(pass_problem("expected", "2026-11-06", "2026-11-06", day), None);
/// assert_eq!(
///     pass_problem("used", "2026-11-06", "2026-11-06", day).as_deref(),
///     Some("That pass has already been used.")
/// );
/// assert_eq!(
///     pass_problem("expected", "2026-11-09", "2026-11-06", day).as_deref(),
///     Some("That pass is for 2026-11-09, not today.")
/// );
/// ```
#[must_use]
pub fn pass_problem(
    status: &str,
    expected_on: &str,
    today: &str,
    format_day: impl Fn(&str) -> String,
) -> Option<String> {
    if status == "used" {
        return Some("That pass has already been used.".to_owned());
    }
    if status == "cancelled" {
        return Some("That visit was called off.".to_owned());
    }
    if expected_on > today {
        return Some(format!(
            "That pass is for {}, not today.",
            format_day(expected_on)
        ));
    }
    if expected_on < today {
        return Some(format!(
            "That pass was for {} and has run out.",
            format_day(expected_on)
        ));
    }
    None
}

/// Whether the gate may find a visitor already inside from an earlier day: they were never
/// checked out.
///
/// ```
/// use domain_campus::gate::overstayed;
///
/// assert!(overstayed("2026-11-05", "2026-11-06"));
/// assert!(!overstayed("2026-11-06", "2026-11-06"));
/// ```
#[must_use]
pub fn overstayed(arrived_day: &str, today: &str) -> bool {
    arrived_day < today
}

/// A new pass from random bytes: one letter of the alphabet for each of the first twelve bytes
/// (the low five bits, so every letter is as likely as any other), 60 bits in all. The bytes must
/// come from the system's generator.
///
/// ```
/// use domain_campus::gate::new_pass;
///
/// assert_eq!(new_pass(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]), "0123456789AB");
/// assert_eq!(new_pass(&[255; 12]), "ZZZZZZZZZZZZ");
/// assert_eq!(new_pass(&[1, 2]).len(), 2);
/// ```
#[must_use]
pub fn new_pass(random: &[u8]) -> String {
    random
        .iter()
        .take(GATE_LIMITS.pass_length)
        .filter_map(|byte| CODE_ALPHABET.chars().nth(usize::from(byte & 31)))
        .collect()
}

/// What a pass is looked up by: an HMAC-SHA256 of the institution and the pass under the server's
/// secret, in lower-case hex. The pass is short enough to be typed at a gate, so a plain hash would
/// let anyone holding a copy of the table find every pass by trying them; keying it with a secret
/// the table does not hold means a copy finds nothing, and the institution is part of what is
/// hashed, so the same letters in two institutions are two passes.
///
/// ```
/// use domain_campus::gate::pass_hash;
///
/// let a = pass_hash("secret", "w-1", "7KQ2M9XD0123");
/// assert_eq!(a.len(), 64);
/// assert_ne!(a, pass_hash("secret", "w-2", "7KQ2M9XD0123"));
/// assert_ne!(a, pass_hash("other", "w-1", "7KQ2M9XD0123"));
/// ```
#[must_use]
pub fn pass_hash(secret: &str, workspace_id: &str, pass: &str) -> String {
    // HMAC accepts a key of any length, so `new_from_slice` cannot fail.
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret.as_bytes()) else {
        return String::new();
    };
    mac.update(format!("gate-pass:{workspace_id}:{pass}").as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

/// The last letters of a pass, shown to tell two apart.
///
/// ```
/// use domain_campus::gate::pass_tail;
///
/// assert_eq!(pass_tail("7KQ2M9XD0123"), "0123");
/// assert_eq!(pass_tail("AB"), "AB");
/// ```
#[must_use]
pub fn pass_tail(pass: &str) -> String {
    let letters: Vec<char> = pass.chars().collect();
    letters
        .get(letters.len().saturating_sub(4)..)
        .unwrap_or_default()
        .iter()
        .collect()
}
