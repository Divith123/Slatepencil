//! Account verification, sign-in codes and password reset mail.

use super::{
    Rendered,
    assets_data::color,
    content::{Action, Content, Note, Tone, tones},
    scenes::Scene,
};

const BRAND: &str = "Slatepencil";

fn greeting(name: Option<&str>) -> String {
    name.and_then(|name| name.split_whitespace().next())
        .map_or_else(String::new, |name| format!(", {name}"))
}

fn note(color: &'static str, heading: &str, body: &str) -> Note {
    Note {
        color,
        heading: heading.to_owned(),
        body: body.to_owned(),
    }
}

/// What the code allows the recipient to do.
#[derive(Clone, Copy)]
pub enum AuthCodePurpose {
    /// Sign in.
    SignIn,
    /// Complete the second step of sign-in.
    TwoStep,
    /// Prove ownership of an email address.
    VerifyEmail,
    /// Confirm a change to the account's email address.
    ChangeEmail,
}

impl AuthCodePurpose {
    fn framing(self) -> (Scene, &'static str, &'static str, Tone) {
        match self {
            Self::SignIn => (
                Scene::Poster,
                "Sign-in code",
                "Your sign-in code",
                tones::SUNNY,
            ),
            Self::TwoStep => (
                Scene::Steps,
                "Two-step code",
                "Your two-step code",
                tones::ROSE,
            ),
            Self::VerifyEmail => (
                Scene::Letter,
                "Email check",
                "Your email confirmation code",
                tones::SKY,
            ),
            Self::ChangeEmail => (
                Scene::Switch,
                "New email",
                "Your new email code",
                Tone {
                    hero: color::ORANGE_SOFT,
                    panel: color::NIGHT,
                },
            ),
        }
    }

    fn lead(self, name: Option<&str>) -> String {
        match self {
            Self::SignIn => format!("Enter this code to sign in to {BRAND}{}.", greeting(name)),
            Self::TwoStep => format!("{BRAND} needs this code as the second step of your sign-in."),
            Self::VerifyEmail => {
                "Enter this code to confirm this email address belongs to you.".to_owned()
            }
            Self::ChangeEmail => format!(
                "Enter this code to make this the email address of your {BRAND} account{}.",
                greeting(name)
            ),
        }
    }

    fn notes(self) -> Vec<Note> {
        if matches!(self, Self::ChangeEmail) {
            return vec![
                note(
                    color::LINE,
                    "Until you enter the code",
                    "Your account keeps its old address, and you sign in with it as before.",
                ),
                note(
                    color::ORANGE_NOTE,
                    "After you enter it",
                    "This address becomes the email address of your account.",
                ),
            ];
        }
        vec![
            note(
                color::ORANGE_NOTE,
                "Do not share this code",
                "Slatepencil never asks for it by phone, chat or email. Type it only on the page that requested it.",
            ),
            note(
                color::SKY_NOTE,
                "Did not request it?",
                "Ignore this email. Without the code, nothing changes on your account.",
            ),
        ]
    }
}

/// Email containing a code already issued by the authentication service.
pub struct AuthCode<'a> {
    /// The portal to which the wordmark links.
    pub home_url: &'a str,
    /// The code, including any leading zeroes.
    pub code: &'a str,
    /// Name when known.
    pub name: Option<&'a str>,
    /// How long the code is valid, in minutes.
    pub expires_in_minutes: u32,
    /// The flow that issued the code.
    pub purpose: AuthCodePurpose,
    /// Copyright year in the footer.
    pub year: u16,
}

impl AuthCode<'_> {
    /// Renders the message in HTML and plain text.
    #[must_use]
    pub fn render(&self) -> Rendered {
        let (scene, eyebrow, heading, tone) = self.purpose.framing();
        let mut page = Content::new(scene, tone, self.home_url, self.year);
        page.preheader = format!("{} is your {BRAND} code.", self.code);
        eyebrow.clone_into(&mut page.eyebrow);
        heading.clone_into(&mut page.heading);
        page.paragraphs = vec![self.purpose.lead(self.name)];
        page.code = Some(self.code.to_owned());
        let minutes = self.expires_in_minutes;
        let unit = if minutes == 1 { "minute" } else { "minutes" };
        page.fineprint = Some(format!("The code expires in {minutes} {unit}."));
        page.notes = self.purpose.notes();
        page.closing = vec![
            "If codes keep arriving that you did not ask for, change your password.".to_owned(),
        ];
        page.render(format!("{heading}: {}", self.code))
    }
}

/// Mail containing a one-time password reset link.
pub struct PasswordReset<'a> {
    /// The portal to which the wordmark links.
    pub home_url: &'a str,
    /// The link created by the authentication service.
    pub url: &'a str,
    /// Name when known.
    pub name: Option<&'a str>,
    /// Copyright year in the footer.
    pub year: u16,
}

impl PasswordReset<'_> {
    /// Renders the message in HTML and plain text.
    #[must_use]
    pub fn render(&self) -> Rendered {
        let mut page = Content::new(Scene::Reset, tones::ROSE, self.home_url, self.year);
        page.preheader = format!("Choose a new {BRAND} password.");
        "Password reset".clone_into(&mut page.eyebrow);
        page.heading = format!("Reset your password{}", greeting(self.name));
        page.paragraphs = vec![format!(
            "Choose a new password for your {BRAND} account. Your current password keeps working until you finish."
        )];
        page.action = Some(Action {
            label: "Choose a new password".to_owned(),
            url: self.url.to_owned(),
        });
        page.fineprint = Some("The link stops working in 1 hour. If you did not ask to reset your password, ignore this email and nothing changes.".to_owned());
        page.notes = vec![
            note(
                color::ORANGE_NOTE,
                "Choosing a password",
                "Use at least 10 characters. A few unrelated words are easier to remember and harder to guess than one short word.",
            ),
            note(
                color::SKY_NOTE,
                "Other devices",
                "A new password signs you out of every other device you are signed in on.",
            ),
        ];
        page.closing = vec![format!(
            "{BRAND} never sends a password by email. If a message asks for yours, do not reply to it."
        )];
        page.render(format!("Reset your {BRAND} password"))
    }
}
