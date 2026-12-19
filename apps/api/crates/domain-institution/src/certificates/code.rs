//! Certificate numbers and the code printed on each certificate.

use domain_core::text::is_js_space;

/// The letters a checking code is written in: Crockford's base 32, no I, L, O or U.
pub const CODE_ALPHABET: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// How long a checking code is, without its dashes.
pub const CODE_LENGTH: usize = 16;

/// `TC-2026-0007`: the template's prefix, the year of issue and the count within both.
///
/// ```
/// use domain_institution::certificates::certificate_number;
///
/// assert_eq!(certificate_number("TC", 2026, 7), "TC-2026-0007");
/// assert_eq!(certificate_number("TC", 2026, 12345), "TC-2026-12345");
/// ```
#[must_use]
pub fn certificate_number(prefix: &str, year: i32, sequence: i32) -> String {
    format!("{prefix}-{year}-{sequence:04}")
}

/// `7KQ2-M9XD-…`: a code in groups of four, the way it is printed.
///
/// ```
/// use domain_institution::certificates::format_code;
///
/// assert_eq!(format_code("7KQ2M9XD0A1B3C4E"), "7KQ2-M9XD-0A1B-3C4E");
/// assert_eq!(format_code(""), "");
/// ```
#[must_use]
pub fn format_code(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    chars
        .chunks(4)
        .map(|group| group.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("-")
}

/// A code as someone typed it, made comparable: capitals, no spaces or dashes, and the letters
/// people confuse with digits read as those digits. Anything that cannot be a code is `None`.
///
/// ```
/// use domain_institution::certificates::read_code;
///
/// assert_eq!(read_code("7kq2-m9xd-0a1b-3c4e").as_deref(), Some("7KQ2M9XD0A1B3C4E"));
/// assert_eq!(read_code("OIL0OIL0OIL0OIL0").as_deref(), Some("0110011001100110"));
/// assert_eq!(read_code("too short"), None);
/// ```
#[must_use]
pub fn read_code(input: &str) -> Option<String> {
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
    if code.encode_utf16().count() != CODE_LENGTH {
        return None;
    }
    code.chars()
        .all(|c| CODE_ALPHABET.contains(c))
        .then_some(code)
}

/// The start of a content hash, in groups of four, short enough to print and compare by eye.
///
/// ```
/// use domain_institution::certificates::fingerprint_of;
///
/// assert_eq!(fingerprint_of("0123456789abcdef0123"), "0123 4567 89AB CDEF");
/// assert_eq!(fingerprint_of(""), "");
/// ```
#[must_use]
pub fn fingerprint_of(hash: &str) -> String {
    let head: Vec<char> = domain_core::text::cut_utf16(hash, 16)
        .to_uppercase()
        .chars()
        .collect();
    head.chunks(4)
        .map(|group| group.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A new checking code: 16 letters of Crockford's base 32, 80 bits from the bytes given (the
/// caller draws them from the system's generator).
///
/// ```
/// use domain_institution::certificates::{new_code, read_code};
///
/// let code = new_code([0xff; 10]);
/// assert_eq!(code, "ZZZZZZZZZZZZZZZZ");
/// assert_eq!(read_code(&code).as_deref(), Some(code.as_str()));
/// assert_eq!(new_code([0; 10]), "0000000000000000");
/// ```
#[must_use]
pub fn new_code(bytes: [u8; 10]) -> String {
    let mut bits: u128 = 0;
    for byte in bytes {
        bits = (bits << 8) | u128::from(byte);
    }
    (0..CODE_LENGTH)
        .rev()
        .filter_map(|i| {
            let index = usize::try_from((bits >> (5 * i)) & 31).ok()?;
            CODE_ALPHABET.chars().nth(index)
        })
        .collect()
}
