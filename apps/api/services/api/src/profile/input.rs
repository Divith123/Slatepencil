//! The profile request body, judged as `profile.dto.ts` declared it.
//! `tests/parity/people/profile_dto.rs` holds it to the legacy pipe on seeded input.

use api_contract::ApiError;
use serde_json::Value;

use crate::http::pipe::{Check, Kept, Prop, Test, check};

/// The most characters a picture sent as a data URL may take: a 1 MB picture grows by a third as
/// base64, and the rest is the header.
pub const DATA_URL_MAX: usize = 2_000_000;

static PICTURE: [Prop; 1] = [Prop::new(
    "dataUrl",
    &[
        Check::said(Test::IsString, "Choose a picture."),
        Check::said(
            Test::MaxLength(DATA_URL_MAX),
            "That picture is over 1 MB. Choose a smaller one.",
        ),
    ],
)];

/// The picture to set (`PictureBody`).
///
/// # Errors
///
/// The sentence of the field that is wrong.
pub(super) fn picture_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &PICTURE)
}

/// The kept fields of the picture body, for the parity test against the legacy pipe.
///
/// # Errors
///
/// The sentence of the field that is wrong.
pub fn judged(body: &Value) -> Result<Value, ApiError> {
    picture_body(body).map(Kept::into_value)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_data_url_may_take_two_million_characters_and_not_one_more() {
        let at = |n: usize| json!({"dataUrl": "x".repeat(n)});
        assert!(picture_body(&at(DATA_URL_MAX)).is_ok());
        assert_eq!(
            picture_body(&at(DATA_URL_MAX + 1)).unwrap_err().to_string(),
            "That picture is over 1 MB. Choose a smaller one."
        );
    }

    #[test]
    fn a_missing_or_wrong_kind_of_picture_is_refused_with_the_length_sentence_as_the_legacy_does() {
        for body in [json!({}), json!({"dataUrl": 5}), json!({"dataUrl": null})] {
            assert_eq!(
                picture_body(&body).unwrap_err().to_string(),
                "That picture is over 1 MB. Choose a smaller one."
            );
        }
    }
}
