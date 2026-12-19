//! ID cards: the code a card's QR carries, the signature that proves the server made it, what a
//! card is, and whether it opens a door.

mod access;
mod credential;
mod payload;
mod signing;
mod zones;

pub use access::{CardFacts, DENIAL_REASONS, GRANTED_MESSAGE, decide_access, denial_message};
pub use credential::{
    CARD_ACCENTS, CARD_EVENT_KINDS, CARD_LIMITS, HOLDER_KINDS, Limits, REVOKE_REASONS, add_months,
    card_label, card_state, last_day_of_card, validity_problem,
};
pub use payload::{CARD_PAYLOAD_MAX, Payload, payload_text, read_payload};
pub use signing::{code_of, is_signed, sign_card};
pub use zones::{ZONE_DEFAULTS, given_to};
