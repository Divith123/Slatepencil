//! The messages that point at the portal (`notifications.ts`): a message is waiting, a request
//! needs someone or was decided, a notice asks to be confirmed, a webhook was stopped. They name the thing and leave the details
//! behind the sign-in.

use serde::{Deserialize, Serialize};

use super::{
    Rendered, Words,
    content::{Action, Content, Tone, tones},
    lower,
    scenes::Scene,
};

/// Tells a parent there is a message waiting in the portal. It never carries the message itself.
#[derive(Debug, Clone, Copy)]
pub struct MessageNotice<'a> {
    /// The web app the logo and the footer link to.
    pub home_url: &'a str,
    /// The institution's name.
    pub workspace_name: &'a str,
    /// The child it is about, as the portal names them.
    pub child_name: &'a str,
    /// The address of the conversation in the portal.
    pub url: &'a str,
    /// Whether the sender marked it urgent.
    pub urgent: bool,
    /// Whether it asks to be confirmed.
    pub needs_acknowledgement: bool,
    /// The institution's words.
    pub words: &'a Words,
    /// The year printed in the footer.
    pub year: u16,
}

impl MessageNotice<'_> {
    /// Draws the message.
    #[must_use]
    pub fn render(&self) -> Rendered {
        let (school, child, urgent) = (self.workspace_name, self.child_name, self.urgent);
        let tone = if urgent { tones::ROSE } else { tones::SKY };
        let mut content = Content::new(Scene::Portal, tone, self.home_url, self.year);
        content.preheader = format!("A message from {school} is waiting in the portal.");
        content.eyebrow = String::from(if urgent {
            "Urgent message"
        } else {
            "New message"
        });
        content.heading = String::from(if urgent {
            "An urgent message is waiting"
        } else {
            "You have a new message"
        });
        content.paragraphs = vec![
            format!("{school} sent you a message about {child}."),
            if self.needs_acknowledgement {
                "It asks you to confirm that you have read it. You can do that in the portal."
            } else {
                "Open the portal to read it and reply."
            }
            .to_owned(),
        ];
        content.action = Some(Action {
            label: "Read the message".to_owned(),
            url: self.url.to_owned(),
        });
        content.fineprint =
            Some("We do not put the message in the email. Sign in to read it.".to_owned());
        content.closing = vec![format!(
            "You receive this because you are listed as a {} at {school}.",
            self.words.guardian_one
        )];
        content.render(format!(
            "{}{school} sent you a message about {child}",
            if urgent { "Urgent: " } else { "" }
        ))
    }
}

/// Asks someone to open a notice and confirm it. It names the notice and leaves its words behind
/// the sign-in.
#[derive(Debug, Clone, Copy)]
pub struct NoticeReminder<'a> {
    /// The web app the logo and the footer link to.
    pub home_url: &'a str,
    /// The institution's name.
    pub workspace_name: &'a str,
    /// The title of the notice, never its message.
    pub title: &'a str,
    /// Where the notice is read.
    pub url: &'a str,
    /// The institution's words.
    pub words: &'a Words,
    /// The year printed in the footer.
    pub year: u16,
}

impl NoticeReminder<'_> {
    /// Draws the message.
    ///
    /// ```
    /// use domain_operations::mail::{NoticeReminder, Words};
    ///
    /// let mail = NoticeReminder {
    ///     home_url: "https://app.example.test",
    ///     workspace_name: "Maple",
    ///     title: "Sports day",
    ///     url: "https://app.example.test/portal/notices",
    ///     words: &Words::school(),
    ///     year: 2026,
    /// }
    /// .render();
    /// assert_eq!(mail.subject, "Maple asks you to confirm: Sports day");
    /// ```
    #[must_use]
    pub fn render(&self) -> Rendered {
        let (school, title) = (self.workspace_name, self.title);
        let notice = lower(&self.words.notice_one);
        let mut content = Content::new(Scene::Portal, tones::SUNNY, self.home_url, self.year);
        content.preheader = format!("{school} is waiting for you to confirm a {notice}.");
        "Please confirm".clone_into(&mut content.eyebrow);
        "A notice is waiting for you".clone_into(&mut content.heading);
        content.paragraphs = vec![
            format!(
                "{school} asked everyone who gets the {notice} \u{201c}{title}\u{201d} to confirm they have read it."
            ),
            "Open it, read it, and press the button that says you have.".to_owned(),
        ];
        content.action = Some(Action {
            label: "Open the notice".to_owned(),
            url: self.url.to_owned(),
        });
        content.fineprint =
            Some("We do not put the notice in the email. Sign in to read it.".to_owned());
        content.closing = vec![format!(
            "You receive this because the {notice} is addressed to you at {school}."
        )];
        content.render(format!("{school} asks you to confirm: {title}"))
    }
}

/// What an approval message is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ApprovalKind {
    /// A request is waiting for the reader.
    Waiting,
    /// A step waited too long and was handed to the reader.
    Escalated,
    /// The reader's request was approved.
    Approved,
    /// The reader's request was rejected.
    Rejected,
}

impl ApprovalKind {
    /// The kind a worker topic names: `approval.waiting` is `Waiting`.
    ///
    /// ```
    /// use domain_operations::mail::ApprovalKind;
    ///
    /// assert_eq!(ApprovalKind::from_topic("approval.escalated"), Some(ApprovalKind::Escalated));
    /// assert_eq!(ApprovalKind::from_topic("approval.sleeping"), None);
    /// ```
    #[must_use]
    pub fn from_topic(topic: &str) -> Option<Self> {
        match topic.strip_prefix("approval.")? {
            "waiting" => Some(Self::Waiting),
            "escalated" => Some(Self::Escalated),
            "approved" => Some(Self::Approved),
            "rejected" => Some(Self::Rejected),
            _ => None,
        }
    }

    const fn copy(self) -> (&'static str, &'static str, Tone, &'static str) {
        match self {
            Self::Waiting => (
                "Approval needed",
                "An approval is waiting for you",
                tones::SKY,
                "approval needed",
            ),
            Self::Escalated => (
                "Escalated",
                "An approval was escalated to you",
                tones::ROSE,
                "escalated to you",
            ),
            Self::Approved => (
                "Approved",
                "Your request was approved",
                tones::SUNNY,
                "approved",
            ),
            Self::Rejected => (
                "Rejected",
                "Your request was rejected",
                tones::ROSE,
                "rejected",
            ),
        }
    }
}

/// Tells someone a request needs them, was escalated to them, or was decided. It names the
/// request and who asked.
#[derive(Debug, Clone, Copy)]
pub struct Approval<'a> {
    /// The web app the logo and the footer link to.
    pub home_url: &'a str,
    /// The institution's name.
    pub workspace_name: &'a str,
    /// What the message is about.
    pub kind: ApprovalKind,
    /// What approval is asked for, never the details.
    pub title: &'a str,
    /// Who asked.
    pub requester: &'a str,
    /// The name of the step the request is at.
    pub step_name: &'a str,
    /// Where the request is read.
    pub url: &'a str,
    /// The year printed in the footer.
    pub year: u16,
}

impl Approval<'_> {
    /// Draws the message.
    #[must_use]
    pub fn render(&self) -> Rendered {
        let (eyebrow, heading, tone, word) = self.kind.copy();
        let (school, title) = (self.workspace_name, self.title);
        let deciding = matches!(self.kind, ApprovalKind::Waiting | ApprovalKind::Escalated);
        let mut content = Content::new(Scene::Portal, tone, self.home_url, self.year);
        content.preheader = format!("{title} at {school}.");
        eyebrow.clone_into(&mut content.eyebrow);
        heading.clone_into(&mut content.heading);
        content.paragraphs = if deciding {
            vec![
                format!(
                    "{} asked for approval of \u{201c}{title}\u{201d} at {school}.",
                    self.requester
                ),
                format!(
                    "It is waiting at the step \u{201c}{}\u{201d}. Open it to read the details and decide.",
                    self.step_name
                ),
            ]
        } else {
            vec![
                format!("\u{201c}{title}\u{201d} was {word} at {school}."),
                "Open it to see who decided and what they said.".to_owned(),
            ]
        };
        content.action = Some(Action {
            label: if deciding {
                "Open the request"
            } else {
                "See the decision"
            }
            .to_owned(),
            url: self.url.to_owned(),
        });
        content.fineprint =
            Some("We do not put the details in the email. Sign in to read them.".to_owned());
        content.closing = vec![format!(
            "You receive this because of your place at {school}."
        )];
        content.render(format!("{school}: {word}: {title}"))
    }
}

/// Tells the owner of a webhook that it was stopped because its receiver keeps failing. It names
/// the webhook and the reason and carries none of what was being sent.
#[derive(Debug, Clone, Copy)]
pub struct WebhookAlert<'a> {
    /// The web app the logo and the footer link to.
    pub home_url: &'a str,
    /// The institution's name.
    pub workspace_name: &'a str,
    /// The webhook's name.
    pub webhook_name: &'a str,
    /// Why it was stopped, in a sentence.
    pub reason: &'a str,
    /// Where the webhook is read.
    pub url: &'a str,
    /// The year printed in the footer.
    pub year: u16,
}

impl WebhookAlert<'_> {
    /// Draws the message.
    #[must_use]
    pub fn render(&self) -> Rendered {
        let (school, name, reason) = (self.workspace_name, self.webhook_name, self.reason);
        let mut content = Content::new(Scene::Portal, tones::ROSE, self.home_url, self.year);
        reason.clone_into(&mut content.preheader);
        "Needs a look".clone_into(&mut content.eyebrow);
        "A webhook was stopped".clone_into(&mut content.heading);
        content.paragraphs = vec![
            format!("The webhook \u{201c}{name}\u{201d} at {school} was stopped. {reason}"),
            "Nothing is sent to it until someone starts it again. Open it to see what failed, fix the receiver, and start it.".to_owned(),
        ];
        content.action = Some(Action {
            label: "Open the webhook".to_owned(),
            url: self.url.to_owned(),
        });
        content.fineprint = Some("We do not put what was being sent in the email.".to_owned());
        content.closing = vec![format!(
            "You receive this because you own this webhook at {school}."
        )];
        content.render(format!(
            "{school}: the webhook \u{201c}{name}\u{201d} was stopped"
        ))
    }
}
