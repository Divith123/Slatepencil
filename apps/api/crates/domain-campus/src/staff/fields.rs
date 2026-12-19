//! Types of work, statuses and genders as people write them.

use domain_core::text::is_js_space;

/// What a reader made of a word: blank, a known value, or a word nobody knows.
pub type Word<T> = Result<Option<T>, ()>;

fn lowered(input: &str) -> String {
    input.trim_matches(is_js_space).to_lowercase()
}

/// Reads a type of work as people write it. `Ok(None)` is blank.
///
/// # Errors
///
/// `Err(())` for a word nobody knows.
///
/// ```
/// use domain_campus::staff::parse_category;
///
/// assert_eq!(parse_category("Teacher"), Ok(Some("teaching")));
/// assert_eq!(parse_category("  "), Ok(None));
/// assert_eq!(parse_category("pilot"), Err(()));
/// ```
#[allow(clippy::result_unit_err)] // "unknown word" carries nothing more
pub fn parse_category(input: &str) -> Word<&'static str> {
    Ok(Some(match lowered(input).as_str() {
        "" => return Ok(None),
        "teaching" | "teacher" | "teachers" | "faculty" | "lecturer" | "instructor" | "trainer"
        | "academic" => "teaching",
        "administrative" | "administration" | "admin" | "office" | "office staff" | "clerical"
        | "non-teaching" => "administrative",
        "support" | "support staff" | "helper" | "driver" | "security" | "maintenance" => "support",
        _ => return Err(()),
    }))
}

/// Reads an employment status as people write it. `Ok(None)` is blank.
///
/// # Errors
///
/// `Err(())` for a word nobody knows.
///
/// ```
/// use domain_campus::staff::parse_status;
///
/// assert_eq!(parse_status("on leave"), Ok(Some("on-leave")));
/// assert_eq!(parse_status("Retired"), Ok(Some("left")));
/// assert_eq!(parse_status("busy"), Err(()));
/// ```
#[allow(clippy::result_unit_err)] // "unknown word" carries nothing more
pub fn parse_status(input: &str) -> Word<&'static str> {
    Ok(Some(match lowered(input).as_str() {
        "" => return Ok(None),
        "active" | "working" | "current" => "active",
        "on leave" | "on-leave" | "leave" => "on-leave",
        "left" | "resigned" | "retired" | "former" | "inactive" => "left",
        _ => return Err(()),
    }))
}

/// Reads a gender as people write it. `Ok(None)` is blank.
///
/// # Errors
///
/// `Err(())` for a word nobody knows.
///
/// ```
/// use domain_campus::staff::parse_gender;
///
/// assert_eq!(parse_gender("F"), Ok(Some("female")));
/// assert_eq!(parse_gender(""), Ok(None));
/// assert_eq!(parse_gender("robot"), Err(()));
/// ```
#[allow(clippy::result_unit_err)] // "unknown word" carries nothing more
pub fn parse_gender(input: &str) -> Word<&'static str> {
    Ok(Some(match lowered(input).as_str() {
        "" => return Ok(None),
        "male" | "m" | "boy" | "man" => "male",
        "female" | "f" | "girl" | "woman" => "female",
        "other" | "o" | "transgender" | "non-binary" | "nonbinary" => "other",
        _ => return Err(()),
    }))
}
