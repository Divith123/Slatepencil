//! The papers an institution usually asks for.

use domain_core::text::clean_text;

/// The checklist to start with, by the type of institution; an unknown type gets the shortest one.
///
/// # Differs from the legacy
///
/// The legacy looked the type up in an object, so a type spelled like a property every object has
/// (`constructor`) made it fail. An institution's type is chosen from a list, never typed, so this
/// is not reachable.
///
/// ```
/// use domain_institution::admissions::default_checklist;
///
/// assert_eq!(default_checklist("training"), ["Identity proof", "Passport-size photographs"]);
/// assert_eq!(default_checklist("anything else"), ["Identity proof"]);
/// ```
#[must_use]
pub fn default_checklist(kind: &str) -> &'static [&'static str] {
    match kind {
        "school" => &[
            "Birth certificate",
            "Previous school report card",
            "Transfer certificate",
            "Address proof",
            "Passport-size photographs",
        ],
        "college" => &[
            "Previous marksheet",
            "Transfer or migration certificate",
            "Identity proof",
            "Passport-size photographs",
        ],
        "university" => &[
            "Academic transcripts",
            "Identity proof",
            "Passport-size photographs",
            "Statement of purpose",
        ],
        "training" => &["Identity proof", "Passport-size photographs"],
        _ => &["Identity proof"],
    }
}

/// A paper's name as it may be stored: in one line, trimmed and not endless; `None` when nothing
/// is left.
///
/// ```
/// use domain_institution::admissions::clean_paper_name;
///
/// assert_eq!(clean_paper_name("  Birth \n certificate ").as_deref(), Some("Birth certificate"));
/// assert_eq!(clean_paper_name("   "), None);
/// ```
#[must_use]
pub fn clean_paper_name(raw: &str) -> Option<String> {
    let name = clean_text(raw, 80);
    (!name.is_empty()).then_some(name)
}
