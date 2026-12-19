//! What a message says, before it is drawn, and its plain-text twin.

use super::{
    Rendered,
    assets_data::color,
    scenes::{self, Scene},
    shell,
};

/// The colours a mail is dressed in: its picture panel and the panel its code sits on (the legacy
/// `panelText` is only used by compositions with a code to show, which no worker mail has).
#[derive(Clone, Copy)]
pub(super) struct Tone {
    pub hero: &'static str,
    pub panel: &'static str,
}

/// What each kind of message is dressed in, so a person knows which it is before reading a word.
pub(super) mod tones {
    use super::{Tone, color};

    pub(in crate::mail) const SUNNY: Tone = Tone {
        hero: color::YELLOW_SOFT,
        panel: color::NIGHT,
    };
    pub(in crate::mail) const SKY: Tone = Tone {
        hero: color::SKY_SOFT,
        panel: color::YELLOW,
    };
    pub(in crate::mail) const ROSE: Tone = Tone {
        hero: color::ACCENT_SOFT,
        panel: color::ACCENT_SOLID,
    };
}

/// A short titled paragraph under the main content.
pub(super) struct Note {
    pub color: &'static str,
    pub heading: String,
    pub body: String,
}

/// A labelled fact about the message.
pub(super) struct Fact {
    pub label: String,
    pub value: String,
}

/// The button of a message.
pub(super) struct Action {
    pub label: String,
    pub url: String,
}

/// Everything a composition draws. A scene decides where each part sits.
pub(super) struct Content {
    pub scene: Scene,
    pub preheader: String,
    pub eyebrow: String,
    pub heading: String,
    pub tone: Tone,
    pub paragraphs: Vec<String>,
    pub code: Option<String>,
    pub action: Option<Action>,
    pub fineprint: Option<String>,
    pub notes: Vec<Note>,
    pub facts: Option<Vec<Fact>>,
    pub chips: Option<Vec<String>>,
    pub chips_label: String,
    pub closing: Vec<String>,
    pub home_url: String,
    pub year: u16,
}

const SIGN_OFF: &str = "The Slatepencil team";

impl Content {
    /// A message with nothing optional filled in.
    pub(super) fn new(scene: Scene, tone: Tone, home_url: &str, year: u16) -> Self {
        Self {
            scene,
            preheader: String::new(),
            eyebrow: String::new(),
            heading: String::new(),
            tone,
            paragraphs: Vec::new(),
            code: None,
            action: None,
            fineprint: None,
            notes: Vec::new(),
            facts: None,
            chips: None,
            chips_label: String::new(),
            closing: Vec::new(),
            home_url: home_url.to_owned(),
            year,
        }
    }

    /// Draws the message and writes its plain-text twin. The sign-off is added to the closing.
    pub(super) fn render(mut self, subject: String) -> Rendered {
        self.closing.push(SIGN_OFF.to_owned());
        Rendered {
            subject,
            html: shell::shell(&self, &scenes::draw(&self)),
            text: plain_text(&self),
        }
    }
}

fn plain_text(content: &Content) -> String {
    let mut lines: Vec<String> = vec![content.heading.clone(), String::new()];
    for paragraph in &content.paragraphs {
        lines.push(paragraph.clone());
        lines.push(String::new());
    }
    if let Some(code) = &content.code {
        lines.push(code.clone());
        lines.push(String::new());
    }
    if let Some(action) = &content.action {
        lines.push(format!("{}:", action.label));
        lines.push(action.url.clone());
        lines.push(String::new());
    }
    if let Some(fineprint) = &content.fineprint {
        lines.push(fineprint.clone());
        lines.push(String::new());
    }
    if let Some(facts) = &content.facts {
        let joined: Vec<String> = facts
            .iter()
            .map(|f| format!("{}: {}", f.label, f.value))
            .collect();
        lines.push(joined.join("\n"));
        lines.push(String::new());
    }
    if let Some(chips) = &content.chips {
        lines.push(format!("{}: {}", content.chips_label, chips.join(", ")));
        lines.push(String::new());
    }
    for note in &content.notes {
        let stop = note
            .heading
            .chars()
            .last()
            .is_some_and(|c| matches!(c, '.' | '?' | '!'));
        let heading = if stop {
            note.heading.clone()
        } else {
            format!("{}.", note.heading)
        };
        lines.push(format!("{heading} {}", note.body));
        lines.push(String::new());
    }
    for line in &content.closing {
        lines.push(line.clone());
        lines.push(String::new());
    }
    lines.join("\n").trim_end().to_owned()
}
