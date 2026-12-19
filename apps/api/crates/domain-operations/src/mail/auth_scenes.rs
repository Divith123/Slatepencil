//! Compositions for the account mail. The shared shell and blocks carry the design tokens.

use std::fmt::Write as _;

use super::{
    assets_data::{color, radius},
    blocks::{
        Align, Corner, FONT_FAMILY, badge, band, button, closing, corners, escape_html,
        fallback_link, font, gap, mascot, para, pill, small, space, spacer, table, title,
    },
    content::{Content, Note},
    scenes::{note_body, note_heading},
};

fn paragraphs(content: &Content, align: Align, ink: &str) -> String {
    content
        .paragraphs
        .iter()
        .map(|text| para(text, align, ink))
        .collect()
}

fn fineprint(content: &Content, ink: &str) -> String {
    content
        .fineprint
        .as_deref()
        .map_or_else(String::new, |text| small(text, Align::Center, ink))
}

fn digits(code: &str, tile: &str, ink: &str) -> String {
    let cells = code.chars().map(|character| format!(
        "<td align=\"center\" class=\"digit\" width=\"56\" height=\"72\" bgcolor=\"{tile}\" style=\"width:56px;height:72px;background:{tile};{}{}\">{}</td>",
        corners(Corner::Md), font(FONT_FAMILY, 40, 72, 700, ink), escape_html(&character.to_string())
    )).collect::<Vec<_>>().join("<td class=\"gap\" width=\"8\" style=\"width:8px;font-size:1px;line-height:1px;\">&nbsp;</td>");
    table(&format!("<tr>{cells}</tr>"), "align=\"center\"", "")
}

fn full_table(rows: &str) -> String {
    table(rows, "width=\"100%\"", "width:100%;")
}

pub(super) fn poster(content: &Content) -> String {
    let hero = content.tone.hero;
    let header = full_table(&format!(
        "<tr><td class=\"stack\" width=\"60%\" valign=\"middle\" style=\"width:60%;padding:0 0 {}px;\">{}{}{}{}{}</td><td class=\"stack\" width=\"40%\" valign=\"bottom\" align=\"center\" style=\"width:40%;\">{}</td></tr>",
        space(10),
        pill(&content.eyebrow, color::CARD, Align::Left),
        gap(20),
        title(&content.heading, 36, Align::Left, color::INK),
        gap(12),
        paragraphs(content, Align::Left, color::INK),
        mascot(180, Align::Center),
    ));
    let mut rules = String::new();
    for note in &content.notes {
        let _ = write!(
            rules,
            "<td class=\"stack\" width=\"50%\" valign=\"top\" style=\"width:50%;padding:0 {}px {}px 0;\"><div style=\"border-left:4px solid {hero};padding-left:{}px;\">{}{}</div></td>",
            space(2),
            space(4),
            space(3),
            note_heading(&note.heading),
            note_body(&note.body, color::MUTED),
        );
    }
    [
        band(&header, hero, &format!("{}px {}px 0", space(12), space(10))),
        band(
            &[
                digits(
                    content.code.as_deref().unwrap_or_default(),
                    content.tone.panel,
                    color::INVERTED,
                ),
                gap(20),
                fineprint(content, color::MUTED),
            ]
            .concat(),
            color::CARD,
            &format!("{}px {}px {}px", space(10), space(10), space(6)),
        ),
        band(
            &full_table(&format!("<tr>{rules}</tr>")),
            color::CARD,
            &format!("{}px {}px", space(2), space(10)),
        ),
        spacer(space(4)),
        closing(&content.closing, color::NIGHT, color::INVERTED),
    ]
    .concat()
}

fn step_pill(label: &str, bg: &str) -> String {
    format!(
        "<td align=\"center\" bgcolor=\"{bg}\" style=\"background:{bg};border-radius:{}px;padding:8px 18px;{}\">{label}</td>",
        radius::PILL,
        font(FONT_FAMILY, 13, 18, 700, color::INK)
    )
}

pub(super) fn steps(content: &Content) -> String {
    let marker = table(
        &format!(
            "<tr>{}<td width=\"32\" style=\"width:32px;border-top:2px solid {};font-size:1px;line-height:1px;\">&nbsp;</td>{}</tr>",
            step_pill("&#10003; Password", content.tone.hero),
            color::MUTED,
            step_pill("2 Code", color::CARD)
        ),
        "align=\"center\"",
        "",
    );
    let mut tiles = String::new();
    for note in &content.notes {
        let _ = write!(
            tiles,
            "<td class=\"stack\" width=\"50%\" valign=\"top\" style=\"width:50%;padding:0 {}px {}px 0;border-top:3px solid {};\">{}{}{}</td>",
            space(3),
            space(4),
            color::ACCENT,
            gap(12),
            note_heading(&note.heading),
            note_body(&note.body, color::MUTED),
        );
    }
    [
        band(
            &[
                pill(&content.eyebrow, content.tone.hero, Align::Center),
                gap(20),
                title(&content.heading, 40, Align::Center, color::INVERTED),
                gap(12),
                paragraphs(content, Align::Center, color::LINE),
                gap(8),
                marker,
            ]
            .concat(),
            color::NIGHT,
            &format!("{}px {}px {}px", space(12), space(10), space(10)),
        ),
        band(
            &[
                mascot(120, Align::Center),
                gap(16),
                digits(
                    content.code.as_deref().unwrap_or_default(),
                    color::CARD,
                    color::INK,
                ),
                gap(20),
                fineprint(content, color::INK),
            ]
            .concat(),
            content.tone.hero,
            &format!("{}px {}px {}px", space(8), space(10), space(8)),
        ),
        band(
            &full_table(&format!("<tr>{tiles}</tr>")),
            color::CARD,
            &format!("{}px {}px {}px", space(8), space(10), space(2)),
        ),
        closing(&content.closing, color::ACCENT_NOTE, color::INK),
    ]
    .concat()
}

fn switch_side(note: Option<&Note>, bg: &str) -> String {
    note.map_or_else(String::new, |note| format!(
        "<td class=\"stack\" width=\"46%\" valign=\"top\" bgcolor=\"{bg}\" style=\"width:46%;background:{bg};{}padding:{}px;\">{}{}{}</td>",
        corners(Corner::Lg), space(6), note_heading(&note.heading), gap(8), note_body(&note.body, color::INK),
    ))
}

pub(super) fn switch_address(content: &Content) -> String {
    let flow = full_table(&format!(
        "<tr>{}<td class=\"arrow\" width=\"8%\" align=\"center\" style=\"width:8%;{}\">&rarr;</td>{}</tr>",
        switch_side(content.notes.first(), color::LINE),
        font(FONT_FAMILY, 28, 32, 600, color::INK),
        switch_side(content.notes.get(1), content.tone.hero)
    ));
    let header = full_table(&format!(
        "<tr><td class=\"stack\" width=\"70%\" valign=\"middle\" style=\"width:70%;\">{}{}{}{}{}</td><td class=\"stack hide\" width=\"30%\" valign=\"top\" align=\"right\" style=\"width:30%;\">{}</td></tr>",
        pill(&content.eyebrow, content.tone.hero, Align::Left),
        gap(16),
        title(&content.heading, 40, Align::Left, color::INK),
        gap(12),
        paragraphs(content, Align::Left, color::INK),
        mascot(140, Align::Left),
    ));
    let panel = content.tone.panel;
    let code_box = full_table(&format!(
        "<tr><td align=\"center\" bgcolor=\"{panel}\" style=\"background:{panel};{}padding:{}px {}px;\"><div style=\"{}letter-spacing:2px;text-transform:uppercase;\">Your code</div>{}<div style=\"{}letter-spacing:12px;text-indent:12px;\">{}</div>{}<div style=\"{}\">{}</div></td></tr>",
        corners(Corner::Lg),
        space(6),
        space(4),
        font(FONT_FAMILY, 12, 16, 700, color::LINE),
        gap(8),
        font(FONT_FAMILY, 48, 56, 700, color::INVERTED),
        escape_html(content.code.as_deref().unwrap_or_default()),
        gap(8),
        font(FONT_FAMILY, 13, 20, 400, color::LINE),
        escape_html(content.fineprint.as_deref().unwrap_or_default()),
    ));
    [
        band(
            &header,
            color::CARD,
            &format!("{}px {}px {}px", space(10), space(10), space(6)),
        ),
        band(&code_box, color::CARD, &format!("0px {}px", space(10))),
        band(
            &flow,
            color::CARD,
            &format!("{}px {}px {}px", space(8), space(10), space(10)),
        ),
        closing(&content.closing, content.tone.hero, color::INK),
    ]
    .concat()
}

pub(super) fn reset(content: &Content) -> String {
    let mut tips = String::new();
    for (index, note) in content.notes.iter().enumerate() {
        let _ = write!(
            tips,
            "<table role=\"presentation\" width=\"100%\" cellpadding=\"0\" cellspacing=\"0\" border=\"0\"><tr><td valign=\"top\" width=\"48\" style=\"width:48px;\">{}</td><td valign=\"top\" style=\"padding:0 0 {}px;\">{}{}{}</td></tr></table>",
            badge(index + 1),
            space(5),
            note_heading(&note.heading),
            gap(4),
            note_body(&note.body, color::INK)
        );
    }
    let (call, link) = content.action.as_ref().map_or_else(
        || (String::new(), String::new()),
        |action| {
            (
                button(&action.label, &action.url),
                fallback_link(&action.url, color::LINE, content.tone.hero),
            )
        },
    );
    [
        band(&[pill(&content.eyebrow, content.tone.hero, Align::Left), gap(20), title(&content.heading, 44, Align::Left, color::INVERTED), gap(16),
            paragraphs(content, Align::Left, color::LINE), gap(8), call, gap(20), link, gap(12), fineprint(content, color::LINE)].concat(),
            color::NIGHT, &format!("{}px {}px {}px", space(12), space(10), space(10))),
        band(&full_table(&format!("<tr><td class=\"stack\" width=\"62%\" valign=\"top\" style=\"width:62%;padding:0 {}px 0 0;\">{tips}</td><td class=\"stack hide\" width=\"38%\" valign=\"bottom\" align=\"center\" style=\"width:38%;\">{}</td></tr>", space(4), mascot(160, Align::Center))),
            content.tone.hero, &format!("{}px {}px 0", space(10), space(10))),
        closing(&content.closing, color::CARD, color::INK),
    ].concat()
}
