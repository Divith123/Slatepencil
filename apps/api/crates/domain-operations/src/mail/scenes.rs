//! Chooses the composition for each message. Account-specific scenes live in `auth_scenes`.
//!
//! The `letter` keeps a code box that the legacy draws even when a message has no code: an absence
//! notice shows an empty dashed box. That is the legacy's output, so it is the Rust's.

use std::fmt::Write as _;

use super::{
    assets_data::color,
    auth_scenes,
    blocks::{
        Align, Corner, FONT_FAMILY, badge, band, button, closing, corners, escape_html,
        fallback_link, font, gap, mascot, para, pill, small, space, table, title,
    },
    content::{Content, Fact, Note},
};

/// Which composition draws a message.
#[derive(Clone, Copy)]
pub(super) enum Scene {
    Poster,
    Steps,
    Letter,
    Switch,
    Reset,
    Ticket,
    Portal,
}

impl Scene {
    /// The name the legacy writes in `data-scene`.
    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Poster => "poster",
            Self::Steps => "steps",
            Self::Letter => "letter",
            Self::Switch => "switch",
            Self::Reset => "reset",
            Self::Ticket => "ticket",
            Self::Portal => "portal",
        }
    }
}

pub(super) fn draw(content: &Content) -> String {
    match content.scene {
        Scene::Poster => auth_scenes::poster(content),
        Scene::Steps => auth_scenes::steps(content),
        Scene::Letter => letter(content),
        Scene::Switch => auth_scenes::switch_address(content),
        Scene::Reset => auth_scenes::reset(content),
        Scene::Ticket => ticket(content),
        Scene::Portal => portal(content),
    }
}

fn paragraphs(content: &Content, align: Align) -> String {
    content
        .paragraphs
        .iter()
        .map(|text| para(text, align, color::INK))
        .collect()
}

fn fineprint(content: &Content, align: Align) -> String {
    content
        .fineprint
        .as_deref()
        .map_or_else(String::new, |text| small(text, align, color::MUTED))
}

pub(super) fn note_heading(text: &str) -> String {
    format!(
        "<div style=\"{}\">{}</div>",
        font(FONT_FAMILY, 18, 26, 600, color::INK),
        escape_html(text)
    )
}

pub(super) fn note_body(text: &str, ink: &str) -> String {
    format!(
        "<div style=\"{}\">{}</div>",
        font(FONT_FAMILY, 13, 20, 400, ink),
        escape_html(text)
    )
}

fn letter(content: &Content) -> String {
    let code = format!(
        "<table role=\"presentation\" align=\"center\" cellpadding=\"0\" cellspacing=\"0\" border=\"0\"><tr><td align=\"center\" style=\"border:2px dashed {};{}padding:{}px {}px;{}letter-spacing:10px;text-indent:10px;background:{};\">{}</td></tr></table>",
        color::INK,
        corners(Corner::Lg),
        space(5),
        space(8),
        font(FONT_FAMILY, 44, 52, 700, color::INK),
        content.tone.panel,
        escape_html(content.code.as_deref().unwrap_or_default())
    );
    let points: String = content
        .notes
        .iter()
        .map(|note| {
            format!(
                "<tr><td valign=\"top\" width=\"24\" style=\"width:24px;padding:6px 0 0;\"><div style=\"width:10px;height:10px;border-radius:5px;background:{};font-size:1px;line-height:1px;\">&nbsp;</div></td><td style=\"padding:0 0 {}px;\">{}{}</td></tr>",
                color::ACCENT,
                space(4),
                note_heading(&note.heading),
                note_body(&note.body, color::MUTED)
            )
        })
        .collect::<Vec<String>>()
        .concat();
    let sheet = table(
        &format!(
            "<tr><td style=\"padding:{}px {}px {}px;\">{}{}{}{}{}{}{}{}{}{}<table role=\"presentation\" width=\"100%\" cellpadding=\"0\" cellspacing=\"0\" border=\"0\">{points}</table></td></tr>",
            space(10),
            space(8),
            space(6),
            pill(&content.eyebrow, content.tone.hero, Align::Center),
            gap(16),
            title(&content.heading, 36, Align::Center, color::INK),
            gap(12),
            paragraphs(content, Align::Center),
            gap(8),
            code,
            gap(16),
            fineprint(content, Align::Center),
            gap(32)
        ),
        "width=\"100%\"",
        &format!(
            "width:100%;background:{};{}",
            color::CARD,
            corners(Corner::Xl)
        ),
    );
    [
        band(
            &mascot(160, Align::Center),
            content.tone.hero,
            &format!("{}px {}px 0", space(10), space(10)),
        ),
        band(
            &sheet,
            content.tone.hero,
            &format!("0 {}px {}px", space(6), space(10)),
        ),
        closing(&content.closing, color::NIGHT, color::INVERTED),
    ]
    .concat()
}

fn ticket_cells(facts: &[Fact]) -> String {
    facts
        .iter()
        .enumerate()
        .map(|(index, fact)| {
            let divider = if index > 0 {
                format!("border-left:1px solid {};", color::LINE)
            } else {
                String::new()
            };
            format!(
                "<td class=\"stack\" valign=\"top\" style=\"padding:{}px {}px;{divider}\"><div style=\"{}letter-spacing:1.4px;text-transform:uppercase;\">{}</div>{}<div style=\"{}\">{}</div></td>",
                space(5),
                space(4),
                font(FONT_FAMILY, 11, 16, 700, color::MUTED),
                escape_html(&fact.label),
                gap(4),
                font(FONT_FAMILY, 16, 24, 600, color::INK),
                escape_html(&fact.value)
            )
        })
        .collect::<Vec<String>>()
        .concat()
}

fn ticket(content: &Content) -> String {
    let facts = content.facts.as_deref().unwrap_or_default();
    let cells = ticket_cells(facts);
    let (action, link) = content.action.as_ref().map_or_else(
        || (String::new(), String::new()),
        |a| {
            (
                button(&a.label, &a.url),
                fallback_link(&a.url, color::MUTED, color::LINK),
            )
        },
    );
    let card = table(
        &format!(
            "<tr><td><table role=\"presentation\" width=\"100%\" cellpadding=\"0\" cellspacing=\"0\" border=\"0\"><tr>{cells}</tr></table></td></tr><tr><td style=\"border-top:2px dashed {};padding:{}px {}px {}px;\">{action}{}{link}{}{}</td></tr>",
            color::LINE,
            space(7),
            space(6),
            space(6),
            gap(16),
            gap(8),
            fineprint(content, Align::Center)
        ),
        "width=\"100%\"",
        &format!(
            "width:100%;border:1px solid {};{}",
            color::LINE,
            corners(Corner::Lg)
        ),
    );
    let rows: String = content
        .notes
        .iter()
        .enumerate()
        .map(|(index, note)| ticket_note(index, note))
        .collect::<Vec<String>>()
        .concat();
    let header = table(
        &format!(
            "<tr><td class=\"stack\" width=\"34%\" valign=\"bottom\" style=\"width:34%;\">{}</td><td class=\"stack\" width=\"66%\" valign=\"middle\" style=\"width:66%;padding:0 0 {}px;\">{}{}{}</td></tr>",
            mascot(160, Align::Left),
            space(8),
            pill(&content.eyebrow, color::CARD, Align::Left),
            gap(16),
            title(&content.heading, 36, Align::Left, color::INK)
        ),
        "width=\"100%\"",
        "width:100%;",
    );
    [
        band(
            &header,
            content.tone.hero,
            &format!("{}px {}px 0", space(10), space(10)),
        ),
        band(
            &paragraphs(content, Align::Left),
            color::CARD,
            &format!("{}px {}px 0", space(8), space(10)),
        ),
        band(
            &card,
            color::CARD,
            &format!("{}px {}px {}px", space(2), space(10), space(8)),
        ),
        band(
            &table(&rows, "width=\"100%\"", "width:100%;"),
            color::CARD,
            &format!("0 {}px {}px", space(10), space(8)),
        ),
        closing(&content.closing, color::NIGHT, color::INVERTED),
    ]
    .concat()
}

fn ticket_note(index: usize, note: &Note) -> String {
    format!(
        "<tr><td style=\"padding:0 0 {}px;\"><table role=\"presentation\" width=\"100%\" cellpadding=\"0\" cellspacing=\"0\" border=\"0\"><tr><td bgcolor=\"{}\" style=\"background:{};{}padding:{}px {}px;\"><table role=\"presentation\" cellpadding=\"0\" cellspacing=\"0\" border=\"0\"><tr><td valign=\"top\" width=\"48\" style=\"width:48px;\">{}</td><td valign=\"top\">{}{}{}</td></tr></table></td></tr></table></td></tr>",
        space(3),
        note.color,
        note.color,
        corners(Corner::Lg),
        space(5),
        space(6),
        badge(index + 1),
        note_heading(&note.heading),
        gap(4),
        note_body(&note.body, color::INK)
    )
}

fn chip(label: &str, index: usize, span: usize) -> String {
    let tints = [
        color::ORANGE_NOTE,
        color::ACCENT_NOTE,
        color::YELLOW_SOFT,
        color::ACCENT_SOFT,
        color::ORANGE_NOTE,
    ];
    let tint = tints.get(index % tints.len()).copied().unwrap_or_default();
    let width = if span == 1 { "49%" } else { "100%" };
    format!(
        "<td colspan=\"{span}\" width=\"{width}\" align=\"center\" bgcolor=\"{tint}\" style=\"background:{tint};{}padding:{}px {}px;{}\">{}</td>",
        corners(Corner::Md),
        space(4),
        space(3),
        font(FONT_FAMILY, 15, 22, 600, color::INK),
        escape_html(label)
    )
}

fn chip_rows(items: &[String]) -> String {
    let mut lines = String::new();
    for (pair_index, pair) in items.chunks(2).enumerate() {
        let at = pair_index * 2;
        let cells = match pair {
            [one, two] => format!(
                "{}<td width=\"8\" style=\"width:8px;font-size:1px;\">&nbsp;</td>{}",
                chip(one, at, 1),
                chip(two, at + 1, 1)
            ),
            [one] => chip(one, at, 3),
            _ => String::new(),
        };
        let _ = write!(
            lines,
            "<tr>{cells}</tr><tr><td colspan=\"3\" height=\"8\" style=\"height:8px;font-size:1px;line-height:1px;\">&nbsp;</td></tr>"
        );
    }
    lines
}

fn portal(content: &Content) -> String {
    let items = content.chips.as_deref().unwrap_or_default();
    let (action, link) = content.action.as_ref().map_or_else(
        || (String::new(), String::new()),
        |a| {
            (
                button(&a.label, &a.url),
                fallback_link(&a.url, color::MUTED, color::LINK),
            )
        },
    );
    let note = content.notes.first().map_or_else(String::new, |note| {
        band(
            &format!(
                "{}{}{}",
                note_heading(&note.heading),
                gap(4),
                note_body(&note.body, color::INK)
            ),
            note.color,
            &format!("{}px {}px", space(6), space(10)),
        )
    });
    [
        band(
            &[
                pill(&content.eyebrow, color::CARD, Align::Center),
                gap(20),
                title(&content.heading, 44, Align::Center, color::INK),
                gap(16),
                paragraphs(content, Align::Center),
                gap(8),
                mascot(160, Align::Center),
            ]
            .concat(),
            content.tone.hero,
            &format!("{}px {}px 0", space(10), space(10)),
        ),
        band(
            &format!(
                "<div style=\"{}letter-spacing:1.6px;text-transform:uppercase;text-align:center;\">{}</div>{}{}",
                font(FONT_FAMILY, 13, 18, 700, color::MUTED),
                escape_html(&content.chips_label),
                gap(16),
                table(&chip_rows(items), "width=\"100%\"", "width:100%;")
            ),
            color::CARD,
            &format!("{}px {}px {}px", space(10), space(10), space(2)),
        ),
        band(
            &[action, gap(16), link, gap(8), fineprint(content, Align::Center)].concat(),
            color::CARD,
            &format!("{}px {}px {}px", space(2), space(10), space(8)),
        ),
        note,
        closing(&content.closing, color::NIGHT, color::INVERTED),
    ]
    .concat()
}
