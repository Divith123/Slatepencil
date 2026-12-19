//! The messages the worker sends, as subject, plain text and HTML.
//!
//! Ported from `legacy/src/email/templates` and held to the legacy by `parity_mail`: the subject
//! and text byte for byte on 200 seeds each, and the HTML by its SHA-256. Nothing here sends; the
//! worker's `Mailer` does, and nothing here reads a clock, so the year in the footer is passed in.
//!
//! The institution's vocabulary lives in `domain-institution`, which this crate does not depend
//! on. [`Words`] holds the six words these messages use; the worker fills it from the
//! institution's `Terms`, and [`Words::school`] is what the legacy says for an institution that
//! never answered the registration questions.

mod auth;
mod auth_scenes;
mod blocks;
mod content;
mod notifications;
mod scenes;
mod shell;
mod templates;

#[rustfmt::skip]
pub mod assets_data;

use serde::{Deserialize, Serialize};

pub use auth::{AuthCode, AuthCodePurpose, PasswordReset};
pub use notifications::{Approval, ApprovalKind, MessageNotice, NoticeReminder, WebhookAlert};
pub use templates::{AbsenceNotice, Invitation, ParentInvitation};

/// A finished message, ready for a transport.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rendered {
    /// The subject line.
    pub subject: String,
    /// The plain-text twin of the page.
    pub text: String,
    /// The page.
    pub html: String,
}

/// A picture that travels inside the message and is shown with `<img src="cid:…">`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InlineImage {
    /// The id the markup refers to.
    pub cid: &'static str,
    /// The file name.
    pub filename: &'static str,
    /// The media type.
    pub content_type: &'static str,
    /// The file, base64 encoded.
    pub base64: &'static str,
}

/// The two pictures every message carries.
pub const INLINE_IMAGES: [InlineImage; 2] = [
    InlineImage {
        cid: blocks::CID_WORDMARK,
        filename: "slatepencil.png",
        content_type: "image/png",
        base64: assets_data::WORDMARK_PNG_BASE64,
    },
    InlineImage {
        cid: blocks::CID_MASCOT,
        filename: "mascot.png",
        content_type: "image/png",
        base64: assets_data::MASCOT_PNG_BASE64,
    },
];

/// What an institution calls the things a message names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Words {
    /// One institution (`terms.institution.one`).
    pub institution_one: String,
    /// One guardian (`terms.guardian.one`).
    pub guardian_one: String,
    /// Several parents (`terms.parent.many`).
    pub parent_many: String,
    /// One notice (`terms.notice.one`).
    pub notice_one: String,
    /// Several notices (`terms.notice.many`).
    pub notice_many: String,
    /// The timetable's name (`terms.modules.timetable`).
    pub timetable: String,
}

impl Words {
    /// A school, in international English: what the legacy says when nothing else is known.
    ///
    /// ```
    /// use domain_operations::mail::Words;
    ///
    /// assert_eq!(Words::school().institution_one, "School");
    /// ```
    #[must_use]
    pub fn school() -> Self {
        use assets_data::school;
        Self {
            institution_one: school::INSTITUTION_ONE.to_owned(),
            guardian_one: school::GUARDIAN_ONE.to_owned(),
            parent_many: school::PARENT_MANY.to_owned(),
            notice_one: school::NOTICE_ONE.to_owned(),
            notice_many: school::NOTICE_MANY.to_owned(),
            timetable: school::TIMETABLE.to_owned(),
        }
    }
}

/// A word for the middle of a sentence: `"Class teacher"` becomes `"class teacher"`, and a part
/// written in capitals (`"ID"`) is kept.
///
/// ```
/// use domain_operations::mail::lower;
///
/// assert_eq!(lower("Class Teacher"), "class teacher");
/// assert_eq!(lower("Student ID"), "student ID");
/// ```
#[must_use]
pub fn lower(word: &str) -> String {
    word.split(' ')
        .map(|part| {
            let shouting = part.chars().count() >= 2
                && part
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '.');
            if shouting {
                part.to_owned()
            } else {
                part.to_lowercase()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The address of `path` on the origin of `home`, as `new URL(path, home).href` writes it for the
/// absolute paths the messages use: the path replaces whatever path `home` has.
///
/// ```
/// use domain_operations::mail::link_on;
///
/// assert_eq!(link_on("https://app.example.test", "/approvals/7"), "https://app.example.test/approvals/7");
/// assert_eq!(link_on("https://x.example/app?a=1", "/portal/messages/2"), "https://x.example/portal/messages/2");
/// ```
#[must_use]
pub fn link_on(home: &str, path: &str) -> String {
    let after_scheme = home.find("://").map_or(0, |at| at + 3);
    let end = home
        .get(after_scheme..)
        .and_then(|rest| rest.find(['/', '?', '#']))
        .map_or(home.len(), |at| after_scheme + at);
    format!("{}{path}", home.get(..end).unwrap_or(home))
}
