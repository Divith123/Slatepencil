//! Where one recipient stands on a form.

use serde::Serialize;

/// Where one recipient stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum RecipientState {
    /// Has not answered.
    #[serde(rename = "waiting")]
    Waiting,
    /// Answered a form that asks no consent.
    #[serde(rename = "answered")]
    Answered,
    /// Consent given.
    #[serde(rename = "given")]
    Given,
    /// Consent declined.
    #[serde(rename = "declined")]
    Declined,
    /// Consent given and taken back.
    #[serde(rename = "withdrawn")]
    Withdrawn,
    /// Consent was given for words that have changed since.
    #[serde(rename = "renew")]
    Renew,
    /// The answers were erased; the fact that they were given stays.
    #[serde(rename = "erased")]
    Erased,
}

impl RecipientState {
    /// The word the API uses.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Answered => "answered",
            Self::Given => "given",
            Self::Declined => "declined",
            Self::Withdrawn => "withdrawn",
            Self::Renew => "renew",
            Self::Erased => "erased",
        }
    }

    /// The state a word names.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        Some(match word {
            "waiting" => Self::Waiting,
            "answered" => Self::Answered,
            "given" => Self::Given,
            "declined" => Self::Declined,
            "withdrawn" => Self::Withdrawn,
            "renew" => Self::Renew,
            "erased" => Self::Erased,
            _ => return None,
        })
    }
}

/// A response on file: the version answered and the consent decision (`given`, `declined`,
/// `withdrawn`), if the form asked for one.
#[derive(Debug, Clone, Copy)]
pub struct ResponseFact<'a> {
    /// The version answered.
    pub version: i32,
    /// The consent decision.
    pub consent: Option<&'a str>,
}

/// Where one recipient stands. A response from before the consent text last changed no longer
/// counts: it has to be renewed. Erased answers leave the fact that they were given, and an
/// anonymous form never kept a link back to say more.
///
/// ```
/// use domain_operations::forms::{RecipientState, ResponseFact, recipient_state};
///
/// let given = ResponseFact { version: 1, consent: Some("given") };
/// assert_eq!(recipient_state(true, false, 2, true, Some(given)), RecipientState::Renew);
/// assert_eq!(recipient_state(true, false, 1, false, None), RecipientState::Waiting);
/// ```
#[must_use]
pub fn recipient_state(
    asks_consent: bool,
    anonymous: bool,
    consent_version: i32,
    responded: bool,
    response: Option<ResponseFact<'_>>,
) -> RecipientState {
    let Some(response) = response else {
        if !responded {
            return RecipientState::Waiting;
        }
        return if anonymous {
            RecipientState::Answered
        } else {
            RecipientState::Erased
        };
    };
    if !asks_consent {
        return RecipientState::Answered;
    }
    match response.consent {
        Some("withdrawn") => RecipientState::Withdrawn,
        Some("declined") => RecipientState::Declined,
        None => RecipientState::Renew,
        Some(_) if response.version < consent_version => RecipientState::Renew,
        Some(_) => RecipientState::Given,
    }
}
