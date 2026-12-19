//! A form's stored settings laid under what a body says.

use api_contract::ApiError;
use domain_operations::forms::{FormInput, FormKind, limits, read_questions};

use crate::forms::request::input::FormPatch;

/// A form's stored settings laid under what the body says.
pub(in crate::forms) fn blank() -> FormInput {
    FormInput {
        name: String::new(),
        description: String::new(),
        kind: FormKind::Form,
        purpose: String::new(),
        anonymous: false,
        allow_change: true,
        consent_text: String::new(),
        retention_days: limits::RETENTION_DEFAULT,
        closes_on: None,
        all_classes: true,
        class_ids: Vec::new(),
        reviewer_ids: Vec::new(),
        questions: Vec::new(),
    }
}

fn once(items: Vec<String>) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    items
        .into_iter()
        .filter(|item| seen.insert(item.clone()))
        .collect()
}

/// What a body says laid over what is stored. Part of a form may be sent alone.
///
/// # Errors
///
/// The sentence for a question that is not one.
pub(in crate::forms) fn merge(base: &FormInput, patch: &FormPatch) -> Result<FormInput, ApiError> {
    let mut input = FormInput {
        name: patch.name.clone().unwrap_or_else(|| base.name.clone()),
        description: patch
            .description
            .clone()
            .unwrap_or_else(|| base.description.clone()),
        kind: patch.kind.unwrap_or(base.kind),
        purpose: patch
            .purpose
            .clone()
            .unwrap_or_else(|| base.purpose.clone()),
        anonymous: patch.anonymous.unwrap_or(base.anonymous),
        allow_change: patch.allow_change.unwrap_or(base.allow_change),
        consent_text: patch
            .consent_text
            .clone()
            .unwrap_or_else(|| base.consent_text.clone()),
        retention_days: patch.retention_days.unwrap_or(base.retention_days),
        closes_on: patch
            .closes_on
            .clone()
            .unwrap_or_else(|| base.closes_on.clone()),
        all_classes: patch.all_classes.unwrap_or(base.all_classes),
        class_ids: once(
            patch
                .class_ids
                .clone()
                .unwrap_or_else(|| base.class_ids.clone()),
        ),
        reviewer_ids: once(
            patch
                .reviewer_ids
                .clone()
                .unwrap_or_else(|| base.reviewer_ids.clone()),
        ),
        questions: match &patch.questions {
            Some(raw) => read_questions(raw).map_err(ApiError::invalid)?,
            None => base.questions.clone(),
        },
    };
    // Nobody can change an answer they cannot be traced to.
    if input.anonymous {
        input.allow_change = false;
    }
    Ok(input)
}

/// Whether the parts of a form a recipient sees differ. The legacy compared `JSON.stringify` of
/// the stored questions (keys in the order the database returns them) with those just read (keys in
/// the order they are written), so questions sent in a body always counted as changed unless both
/// lists were empty.
pub(in crate::forms) fn wording_differs(
    before: &FormInput,
    after: &FormInput,
    questions_sent: bool,
) -> bool {
    let scalars = |f: &FormInput| {
        (
            f.name.clone(),
            f.description.clone(),
            f.purpose.clone(),
            f.consent_text
                .trim_matches(domain_core::text::is_js_space)
                .to_owned(),
            f.retention_days,
        )
    };
    scalars(before) != scalars(after)
        || (questions_sent && !(before.questions.is_empty() && after.questions.is_empty()))
}
