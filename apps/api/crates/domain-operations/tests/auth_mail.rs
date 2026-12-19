//! Matches the sign-in host's recorded copy, markup and inline assets.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_operations::mail::{AuthCode, AuthCodePurpose, INLINE_IMAGES, PasswordReset};
use serde_json::Value;
use sha2::{Digest, Sha256};

#[test]
fn renders_all_authentication_messages_like_the_existing_service() {
    let fixture: Value =
        serde_json::from_str(include_str!("../../../parity/fixtures/auth_mail.json")).unwrap();
    let mut matched = 0;
    for case in fixture["cases"].as_array().unwrap() {
        let input = &case["input"];
        let name = input["name"].as_str();
        let home_url = input["homeUrl"].as_str().unwrap();
        let actual = match case["name"].as_str().unwrap() {
            "otp" => AuthCode {
                home_url,
                name,
                code: input["code"].as_str().unwrap(),
                expires_in_minutes: u32::try_from(input["expiresInMinutes"].as_u64().unwrap())
                    .unwrap(),
                purpose: match input["purpose"].as_str().unwrap() {
                    "sign-in" => AuthCodePurpose::SignIn,
                    "two-step verification" => AuthCodePurpose::TwoStep,
                    "email verification" => AuthCodePurpose::VerifyEmail,
                    "email change" => AuthCodePurpose::ChangeEmail,
                    other => panic!("unknown purpose {other}"),
                },
                year: 2026,
            }
            .render(),
            "reset" => PasswordReset {
                home_url,
                name,
                url: input["url"].as_str().unwrap(),
                year: 2026,
            }
            .render(),
            "invitation" | "parentInvitation" => continue,
            other => panic!("unknown message {other}"),
        };
        let expected = &case["output"];
        let html = actual.html.replace("© 2026 ONEDOT", "© YYYY ONEDOT");
        let hash = hex::encode(Sha256::digest(html.as_bytes()));
        assert_eq!(actual.subject, expected["subject"].as_str().unwrap());
        assert_eq!(actual.text, expected["text"].as_str().unwrap());
        assert_eq!(
            hash,
            expected["releaseHtmlSha256"].as_str().unwrap(),
            "{}/{}",
            case["name"],
            input["purpose"]
        );
        assert_eq!(
            INLINE_IMAGES.map(|image| image.cid).as_slice(),
            expected["inline"].as_array().unwrap()
        );
        matched += 1;
    }
    assert_eq!(matched, 19);
}
