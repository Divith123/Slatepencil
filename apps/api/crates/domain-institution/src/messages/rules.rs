//! The rules every message obeys.

use domain_core::text::is_js_space;

/// How much a conversation and its messages may hold.
#[derive(Debug, Clone, Copy)]
pub struct MessageLimits {
    /// The longest subject, in UTF-16 units.
    pub subject: usize,
    /// The longest message, in UTF-16 units.
    pub body: usize,
    /// The most messages one conversation holds.
    pub per_conversation: i32,
    /// The most people who hold one conversation.
    pub participants: usize,
    /// The longest preview, in UTF-16 units.
    pub preview: usize,
}

/// The limits the legacy kept.
pub const MESSAGE_LIMITS: MessageLimits = MessageLimits {
    subject: 120,
    body: 5000,
    per_conversation: 500,
    participants: 20,
    preview: 140,
};

fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

/// What is wrong with a message, in words; empty when it may be sent. `subject` is `None` for a
/// reply, which has none.
///
/// ```
/// use domain_institution::messages::message_problems;
///
/// assert!(message_problems(Some("Trip"), "Hello").is_empty());
/// assert_eq!(message_problems(Some(" "), ""), ["Give the conversation a topic.", "Write the message."]);
/// ```
#[must_use]
pub fn message_problems(subject: Option<&str>, body: &str) -> Vec<String> {
    let mut problems = Vec::new();
    if let Some(subject) = subject {
        let subject = subject.trim_matches(is_js_space);
        if subject.is_empty() {
            problems.push("Give the conversation a topic.".to_owned());
        }
        if units(subject) > MESSAGE_LIMITS.subject {
            problems.push(format!(
                "Keep the topic under {} characters.",
                MESSAGE_LIMITS.subject
            ));
        }
    }
    let body = body.trim_matches(is_js_space);
    if body.is_empty() {
        problems.push("Write the message.".to_owned());
    }
    if units(body) > MESSAGE_LIMITS.body {
        problems.push(format!(
            "Keep the message under {} characters.",
            MESSAGE_LIMITS.body
        ));
    }
    problems
}

/// The start of a message for a list, on one line.
///
/// # Differs from the legacy
///
/// `slice` could cut a surrogate pair in half; here a character that would not fit whole is
/// dropped.
///
/// ```
/// use domain_institution::messages::preview_of;
///
/// assert_eq!(preview_of("  a \n b  "), "a b");
/// assert_eq!(preview_of(&"x".repeat(141)).chars().count(), 140);
/// ```
#[must_use]
pub fn preview_of(body: &str) -> String {
    let flat = domain_core::text::collapse_spaces(body);
    if units(&flat) <= MESSAGE_LIMITS.preview {
        return flat;
    }
    let mut cut = domain_core::text::cut_utf16(&flat, MESSAGE_LIMITS.preview - 1);
    cut.truncate(cut.trim_end_matches(is_js_space).len());
    cut.push('…');
    cut
}

/// Which of a delivery's times are known: five independent facts, as the legacy kept five times.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Copy, Default)]
pub struct DeliveryTimes {
    /// Confirmed by the recipient.
    pub acknowledged: bool,
    /// Opened by the recipient.
    pub read: bool,
    /// In front of the recipient.
    pub delivered: bool,
    /// Taken by the mail provider.
    pub accepted: bool,
    /// Refused by the mail provider.
    pub failed: bool,
}

/// The furthest a delivery got, from the times that are known. A refusal after acceptance cannot
/// undo it.
///
/// ```
/// use domain_institution::messages::{DeliveryTimes, stage_of};
///
/// assert_eq!(stage_of(DeliveryTimes::default()), "sent");
/// assert_eq!(stage_of(DeliveryTimes { accepted: true, failed: true, ..Default::default() }), "accepted");
/// ```
#[must_use]
pub const fn stage_of(times: DeliveryTimes) -> &'static str {
    if times.acknowledged {
        "acknowledged"
    } else if times.read {
        "read"
    } else if times.delivered {
        "delivered"
    } else if times.accepted {
        "accepted"
    } else if times.failed {
        "failed"
    } else {
        "sent"
    }
}
