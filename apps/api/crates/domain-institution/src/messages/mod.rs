//! Messages: conversations between the institution's staff and the adults responsible for one
//! child. What may be sent, how a list previews it, and how far a delivery got.
//!
//! Nothing here touches a database.

mod rules;

pub use rules::{
    DeliveryTimes, MESSAGE_LIMITS, MessageLimits, message_problems, preview_of, stage_of,
};
