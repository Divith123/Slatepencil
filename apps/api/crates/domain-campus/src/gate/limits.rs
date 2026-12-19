//! What the gate's text fields are limited to.

/// The longest each text field may be, and the bounds of a search at the gate.
#[derive(Debug, Clone, Copy)]
pub struct GateLimits {
    /// A person's name.
    pub name_max: usize,
    /// A phone number.
    pub phone_max: usize,
    /// A visitor's organisation.
    pub organisation_max: usize,
    /// What a visit is for.
    pub purpose_max: usize,
    /// Whom a visitor came to see.
    pub host_max: usize,
    /// A visitor badge.
    pub badge_max: usize,
    /// What identity document was seen.
    pub id_seen_max: usize,
    /// A note.
    pub note_max: usize,
    /// How a person is related to a child.
    pub relation_max: usize,
    /// The hint that helps the officer recognise a person's identity document.
    pub id_hint_max: usize,
    /// Letters in a visitor's pass, without its dashes.
    pub pass_length: usize,
    /// The fewest letters a search for a child may start from, so the gate cannot browse the
    /// register.
    pub lookup_min: usize,
    /// The most children one search answers with.
    pub lookup_max: i64,
}

/// The limits the gate keeps to.
pub const GATE_LIMITS: GateLimits = GateLimits {
    name_max: 80,
    phone_max: 40,
    organisation_max: 120,
    purpose_max: 200,
    host_max: 80,
    badge_max: 12,
    id_seen_max: 60,
    note_max: 300,
    relation_max: 40,
    id_hint_max: 120,
    pass_length: 12,
    lookup_min: 2,
    lookup_max: 8,
};
