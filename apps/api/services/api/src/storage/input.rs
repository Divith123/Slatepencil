//! The upload body, judged as `storage.dto.ts` declared it. `tests/parity/platform/storage_dto.rs` holds it
//! to the legacy pipe on seeded input.

use api_contract::ApiError;
use serde_json::Value;

use crate::http::pipe::{Check, Kept, Prop, Test, check, text};

static UPLOAD: [Prop; 2] = [
    Prop::new(
        "dataUrl",
        &[
            Check::said(Test::IsString, "dataUrl is required."),
            Check::said(Test::MaxLength(15_000_000), "The image is too large."),
        ],
    ),
    text!("folder", 60),
];

/// An image as a data URL, and the folder to keep it under (`UploadBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(super) fn upload_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &UPLOAD)
}

/// The kept fields of an upload body, for the parity test against the legacy pipe.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn judged(body: &Value) -> Result<Value, ApiError> {
    upload_body(body).map(Kept::into_value)
}
