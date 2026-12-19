//! The doors a card can open, and who is given which when a card is issued.

/// Which holders a zone is given to automatically when a card is issued.
pub const ZONE_DEFAULTS: [&str; 4] = ["none", "students", "staff", "everyone"];

/// Whether a zone is given to a kind of holder when their card is issued.
///
/// ```
/// use domain_campus::cards::given_to;
///
/// assert!(given_to("everyone", "staff"));
/// assert!(given_to("students", "student"));
/// assert!(!given_to("students", "staff"));
/// assert!(!given_to("none", "student"));
/// ```
#[must_use]
pub fn given_to(zone: &str, holder: &str) -> bool {
    zone == "everyone"
        || (zone == "students" && holder == "student")
        || (zone == "staff" && holder == "staff")
}
