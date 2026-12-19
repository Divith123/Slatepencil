//! The assistant's request bodies, judged as `ai.dto.ts` declared them.

use api_contract::ApiError;
use serde_json::Value;

use crate::http::{Check, Checked, Declared, Rule, Test, check};

const TITLE: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: false,
    checks: &[Check::new(Test::IsString), Check::new(Test::MaxLength(400))],
};
const CONTENT: Declared<'static> = Declared {
    optional: false,
    trim: false,
    number: false,
    checks: &[Check::said(Test::IsString, "Write a message first.")],
};

/// A new name for a conversation (`RenameThreadBody`).
///
/// # Errors
///
/// The sentence of the field that is wrong.
pub(super) fn rename_body(body: &Value) -> Result<Checked, ApiError> {
    check(body, &[("title", Rule::Declared(&TITLE))])
}

/// What the person wrote (`MessageBody`).
///
/// # Errors
///
/// "Write a message first." when it is not text.
pub(super) fn message_body(body: &Value) -> Result<Checked, ApiError> {
    check(body, &[("content", Rule::Declared(&CONTENT))])
}

/// The kept fields of one of the assistant's request bodies, named as the DTOs are, for the
/// parity test against the legacy pipe.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn judged(dto: &str, body: &Value) -> Result<Value, ApiError> {
    match dto {
        "rename" => rename_body(body),
        _ => message_body(body),
    }
    .map(Checked::into_value)
}
