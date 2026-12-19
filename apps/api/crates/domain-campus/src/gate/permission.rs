//! What stops a permission from being saved.

use domain_core::{
    calendar::{TimeWindow, window_problems},
    text::is_js_space,
};

use super::grants::PickupEffect;

/// A permission as someone filled it in.
#[derive(Debug, Clone, Copy)]
pub struct PermissionDraft<'a> {
    /// `allow` or `deny`, as sent.
    pub effect: &'a str,
    /// The person's name.
    pub person_name: &'a str,
    /// Why, for a bar.
    pub note: &'a str,
    /// When it holds.
    pub window: &'a TimeWindow,
}

/// What stops a permission from being saved, in words for the person filling it in.
///
/// ```
/// use domain_campus::gate::{PermissionDraft, permission_problems};
/// use domain_core::calendar::TimeWindow;
///
/// let window = TimeWindow::default();
/// let draft = PermissionDraft { effect: "deny", person_name: " ", note: "", window: &window };
/// assert_eq!(
///     permission_problems(&draft),
///     [
///         "Give the name of the person.",
///         "Say why they are barred, so the next person to read it understands.",
///     ]
/// );
/// ```
#[must_use]
pub fn permission_problems(draft: &PermissionDraft<'_>) -> Vec<&'static str> {
    let mut problems = Vec::new();
    if PickupEffect::parse(draft.effect).is_none() {
        problems.push("Say whether this person may collect them or is barred.");
    }
    if draft.person_name.trim_matches(is_js_space).is_empty() {
        problems.push("Give the name of the person.");
    }
    if draft.effect == "deny" && draft.note.trim_matches(is_js_space).is_empty() {
        problems.push("Say why they are barred, so the next person to read it understands.");
    }
    problems.extend(window_problems(draft.window));
    problems
}
