//! What kind of institution this is: a type, and under it a kind that says what it is in plain
//! words. The type and the kind decide which words the product uses.

/// The types, in the order the wizard lists them.
pub const INSTITUTION_TYPES: [&str; 5] = ["school", "college", "university", "training", "other"];

/// Whether `value` names a type.
///
/// ```
/// use domain_institution::workspace::is_institution_type;
///
/// assert!(is_institution_type("college"));
/// assert!(!is_institution_type("hospital"));
/// ```
#[must_use]
pub fn is_institution_type(value: &str) -> bool {
    INSTITUTION_TYPES.contains(&value)
}

/// The kinds under a type, the usual one first.
const fn kinds_of(institution_type: &str) -> &'static [&'static str] {
    // `match` on a `&str` is not allowed in a `const fn` pattern with guards, so compare lengths
    // and bytes through the helper below.
    match institution_type.as_bytes() {
        b"school" => &[
            "k12",
            "primary",
            "secondary",
            "preschool",
            "special",
            "religious",
        ],
        b"college" => &[
            "degree-college",
            "junior-college",
            "community-college",
            "polytechnic",
        ],
        b"university" => &["university", "affiliating-university", "open-university"],
        b"training" => &[
            "coaching",
            "skills",
            "language",
            "arts-academy",
            "sports-academy",
        ],
        b"other" => &["other"],
        _ => &[],
    }
}

/// The kind that stands for a type when nothing more specific is chosen.
///
/// ```
/// use domain_institution::workspace::default_kind;
///
/// assert_eq!(default_kind("school"), "k12");
/// assert_eq!(default_kind("training"), "coaching");
/// ```
#[must_use]
pub fn default_kind(institution_type: &str) -> &'static str {
    kinds_of(institution_type)
        .first()
        .copied()
        .unwrap_or("other")
}

/// Whether `kind` is one of the kinds under `institution_type`.
#[must_use]
pub fn is_kind_of(institution_type: &str, kind: &str) -> bool {
    kinds_of(institution_type).contains(&kind)
}

/// The kind to use: the one saved if it belongs to the type, otherwise the usual one.
///
/// ```
/// use domain_institution::workspace::kind_or;
///
/// assert_eq!(kind_or("college", Some("polytechnic")), "polytechnic");
/// assert_eq!(kind_or("college", Some("k12")), "degree-college");
/// assert_eq!(kind_or("college", None), "degree-college");
/// ```
#[must_use]
pub fn kind_or(institution_type: &str, kind: Option<&str>) -> String {
    match kind {
        Some(kind) if !kind.is_empty() && is_kind_of(institution_type, kind) => kind.to_owned(),
        _ => default_kind(institution_type).to_owned(),
    }
}

/// The kind to keep from a request: the one sent if it belongs to the type, else the usual one;
/// empty for an unknown type.
///
/// ```
/// use domain_institution::workspace::read_kind;
///
/// assert_eq!(read_kind("school", Some("special")), "special");
/// assert_eq!(read_kind("school", Some("coaching")), "k12");
/// assert_eq!(read_kind("hospital", Some("k12")), "");
/// ```
#[must_use]
pub fn read_kind(institution_type: &str, kind: Option<&str>) -> String {
    if !is_institution_type(institution_type) {
        return String::new();
    }
    match kind {
        Some(kind) if is_kind_of(institution_type, kind) => kind.to_owned(),
        _ => default_kind(institution_type).to_owned(),
    }
}
