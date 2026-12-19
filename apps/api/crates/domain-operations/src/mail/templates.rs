//! The absence notice and the two invitations (`templates.ts`).

use super::{
    Rendered, Words,
    assets_data::color,
    content::{Action, Content, Fact, Note, tones},
    lower,
    scenes::Scene,
};

const BRAND: &str = "Slatepencil";
const INVITATION_CLOSING: &str = "If you do not know who invited you, ignore this email.";

fn note(color: &'static str, heading: &str, body: &str) -> Note {
    Note {
        color,
        heading: heading.to_owned(),
        body: body.to_owned(),
    }
}

/// The notice a child's guardian gets the day the child is marked absent.
#[derive(Debug, Clone, Copy)]
pub struct AbsenceNotice<'a> {
    /// The web app the logo and the footer link to.
    pub home_url: &'a str,
    /// The institution's name.
    pub workspace_name: &'a str,
    /// The day the absence was marked.
    pub date: &'a str,
    /// The full names of the reader's children marked absent that day (at least one).
    pub names: &'a [String],
    /// The institution's words.
    pub words: &'a Words,
    /// The year printed in the footer.
    pub year: u16,
}

impl AbsenceNotice<'_> {
    /// Draws the message.
    ///
    /// ```
    /// use domain_operations::mail::{AbsenceNotice, Words};
    ///
    /// let names = vec!["Asha Rao".to_owned()];
    /// let words = Words::school();
    /// let mail = AbsenceNotice {
    ///     home_url: "https://app.example.test",
    ///     workspace_name: "Maple",
    ///     date: "2026-03-04",
    ///     names: &names,
    ///     words: &words,
    ///     year: 2026,
    /// }
    /// .render();
    /// assert_eq!(mail.subject, "Maple: Asha Rao marked absent on 2026-03-04");
    /// ```
    #[must_use]
    pub fn render(&self) -> Rendered {
        let who = match self.names.split_last() {
            Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
            Some((last, _)) => last.clone(),
            None => String::new(),
        };
        let was = if self.names.len() == 1 { "was" } else { "were" };
        let (school, date) = (self.workspace_name, self.date);
        let mut content = Content::new(Scene::Letter, tones::ROSE, self.home_url, self.year);
        content.preheader = format!("{who} {was} marked absent at {school} on {date}.");
        "Absence notice".clone_into(&mut content.eyebrow);
        content.heading = format!("{who} {was} marked absent");
        content.paragraphs = vec![
            format!("On {date}, {school}'s register marked {who} {was} absent for the whole day."),
            "If your child was away for a known reason, such as illness, you can raise a leave request in the portal so the day is recorded as approved leave.".to_owned(),
        ];
        content.facts = Some(vec![Fact {
            label: "Date".to_owned(),
            value: date.to_owned(),
        }]);
        content.notes = vec![note(
            color::ACCENT_NOTE,
            "Was your child actually there?",
            &format!(
                "If this is a mistake, contact the {} office and the register will be corrected.",
                self.words.institution_one
            ),
        )];
        content.closing = vec![format!(
            "You receive this notice because {school} switched on absence alerts."
        )];
        content.render(format!("{school}: {who} marked absent on {date}"))
    }
}

/// The invitation a member of staff gets to join an institution.
#[derive(Debug, Clone, Copy)]
pub struct Invitation<'a> {
    /// The web app the logo and the footer link to.
    pub home_url: &'a str,
    /// Where the invitation is accepted.
    pub url: &'a str,
    /// The institution's name.
    pub workspace_name: &'a str,
    /// Who invited.
    pub inviter_name: &'a str,
    /// The role offered.
    pub role_label: &'a str,
    /// How long the invitation can be accepted.
    pub expires_in_days: u32,
    /// The year printed in the footer.
    pub year: u16,
}

impl Invitation<'_> {
    /// Draws the message.
    #[must_use]
    pub fn render(&self) -> Rendered {
        let (school, inviter, role, days) = (
            self.workspace_name,
            self.inviter_name,
            self.role_label,
            self.expires_in_days,
        );
        let mut content = Content::new(Scene::Ticket, tones::SUNNY, self.home_url, self.year);
        content.preheader = format!("Join {school} on {BRAND}.");
        "You are invited".clone_into(&mut content.eyebrow);
        content.heading = format!("Join {school}");
        content.paragraphs = vec![format!(
            "{inviter} invited you to {school} on {BRAND} as {role}."
        )];
        content.facts = Some(vec![
            Fact {
                label: "Role".to_owned(),
                value: role.to_owned(),
            },
            Fact {
                label: "Invited by".to_owned(),
                value: inviter.to_owned(),
            },
            Fact {
                label: "Valid for".to_owned(),
                value: format!("{days} days"),
            },
        ]);
        content.action = Some(Action {
            label: "Accept invitation".to_owned(),
            url: self.url.to_owned(),
        });
        content.fineprint = Some(format!(
            "The invitation expires in {days} days. If you were not expecting it, ignore this email."
        ));
        content.notes = vec![
            note(
                color::ORANGE_NOTE,
                &format!("Your role: {role}"),
                "The role decides what you can see and change in the workspace.",
            ),
            note(
                color::SKY_NOTE,
                "Your account",
                "If you do not have a Slatepencil account yet, you choose a name and password when you accept. If you do, sign in with this address first.",
            ),
        ];
        content.closing = vec![INVITATION_CLOSING.to_owned()];
        content.render(format!("{inviter} invited you to {school} on {BRAND}"))
    }
}

/// The invitation a parent gets from the institution: it opens the portal, not the staff
/// workspace, and is written in the institution's words.
#[derive(Debug, Clone, Copy)]
pub struct ParentInvitation<'a> {
    /// The web app the logo and the footer link to.
    pub home_url: &'a str,
    /// Where the invitation is accepted.
    pub url: &'a str,
    /// The institution's name.
    pub workspace_name: &'a str,
    /// How long the invitation can be accepted.
    pub expires_in_days: u32,
    /// The institution's words.
    pub words: &'a Words,
    /// The year printed in the footer.
    pub year: u16,
}

impl ParentInvitation<'_> {
    /// Draws the message.
    #[must_use]
    pub fn render(&self) -> Rendered {
        let (school, days) = (self.workspace_name, self.expires_in_days);
        let institution = lower(&self.words.institution_one);
        let mut content = Content::new(Scene::Portal, tones::SKY, self.home_url, self.year);
        content.preheader = format!("Follow your child's {institution} day on {BRAND}.");
        "Parent portal".clone_into(&mut content.eyebrow);
        content.heading = format!("The {school} parent portal");
        content.paragraphs = vec![format!(
            "{school} has set you up on {BRAND}, the {institution}'s portal for {}.",
            lower(&self.words.parent_many)
        )];
        "What you can see".clone_into(&mut content.chips_label);
        content.chips = Some(vec![
            "Attendance".to_owned(),
            "Fees and payments".to_owned(),
            self.words.timetable.clone(),
            "Results".to_owned(),
            self.words.notice_many.clone(),
        ]);
        content.action = Some(Action {
            label: "Open the portal".to_owned(),
            url: self.url.to_owned(),
        });
        content.fineprint = Some(format!(
            "The link expires in {days} days. If you were not expecting it, ignore this email."
        ));
        content.notes = vec![note(
            color::ACCENT_NOTE,
            "Nothing to install",
            "The portal opens in your browser, on a phone or a computer.",
        )];
        content.closing = vec![INVITATION_CLOSING.to_owned()];
        content.render(format!("{school} invited you to the parent portal"))
    }
}
