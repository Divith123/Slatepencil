//! The parts every composition is built from: tables and inline styles only, so a message draws the
//! same in Gmail, Apple Mail and Outlook. Ported from `legacy/src/email/templates/blocks.ts`;
//! `parity_mail` compares against the legacy layout with the current font declarations.

use super::assets_data::{MASCOT_SIZE, color, radius};

pub(super) const CID_WORDMARK: &str = "slatepencil-wordmark";
pub(super) const CID_MASCOT: &str = "slatepencil-mascot";

pub(super) const FONT_FAMILY: &str = "'Noto Sans'";

/// `4px` per step, as `--t-spacing-N`.
pub(super) const fn space(steps: u32) -> u32 {
    steps * 4
}

/// Escapes the five characters that matter in HTML text and attribute values.
pub(super) fn escape_html(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

/// JavaScript's `Math.round` for the positive numbers the layout computes.
fn round(value: f64) -> u32 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    {
        (value + 0.5).floor().max(0.0) as u32
    }
}

pub(super) fn font(family: &str, size: u32, line: u32, weight: u32, ink: &str) -> String {
    format!(
        "font-family:{family};font-size:{size}px;line-height:{line}px;font-weight:{weight};color:{ink};"
    )
}

pub(super) fn spacer(height: u32) -> String {
    format!(
        "<tr><td height=\"{height}\" style=\"height:{height}px;line-height:{height}px;font-size:{height}px;\">&nbsp;</td></tr>"
    )
}

pub(super) fn gap(height: u32) -> String {
    format!(
        "<div style=\"height:{height}px;line-height:{height}px;font-size:{height}px;\">&nbsp;</div>"
    )
}

pub(super) fn row(inner: &str, style: &str) -> String {
    format!("<tr><td style=\"{style}\">{inner}</td></tr>")
}

pub(super) fn table(inner: &str, attrs: &str, style: &str) -> String {
    format!(
        "<table role=\"presentation\" cellpadding=\"0\" cellspacing=\"0\" border=\"0\" {attrs} style=\"{style}\">{inner}</table>"
    )
}

/// A full-width band: colour edge to edge, content inset.
pub(super) fn band(inner: &str, background: &str, padding: &str) -> String {
    format!(
        "<tr><td bgcolor=\"{background}\" style=\"background:{background};padding:{padding};\">{inner}</td></tr>"
    )
}

/// Which radius token a corner uses.
#[derive(Clone, Copy)]
pub(super) enum Corner {
    Md,
    Lg,
    Xl,
}

/// The radii are doubled and the squircle shape is stated for browsers that draw it; the rest keep
/// a rounder rectangle.
pub(super) fn corners(token: Corner) -> String {
    let base = match token {
        Corner::Md => radius::MD,
        Corner::Lg => radius::LG,
        Corner::Xl => radius::XL,
    };
    format!(
        "border-radius:{}px;corner-shape:superellipse(2.2);",
        base * 2
    )
}

/// Where a block sits.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Align {
    Left,
    Center,
}

impl Align {
    const fn css(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
        }
    }
}

pub(super) fn pill(label: &str, background: &str, align: Align) -> String {
    table(
        &format!(
            "<tr><td align=\"center\" bgcolor=\"{background}\" style=\"background:{background};border-radius:{}px;padding:6px 16px;{}letter-spacing:1.6px;text-transform:uppercase;\">{}</td></tr>",
            radius::PILL,
            font(FONT_FAMILY, 12, 16, 700, color::INK),
            escape_html(label)
        ),
        if align == Align::Center {
            "align=\"center\""
        } else {
            ""
        },
        "",
    )
}

pub(super) fn title(text: &str, size: u32, align: Align, ink: &str) -> String {
    format!(
        "<h1 class=\"h1\" style=\"margin:0;{}text-align:{};mso-line-height-rule:exactly;\">{}</h1>",
        font(FONT_FAMILY, size, round(f64::from(size) * 1.1), 600, ink),
        align.css(),
        escape_html(text)
    )
}

pub(super) fn para(text: &str, align: Align, ink: &str) -> String {
    format!(
        "<p style=\"margin:0 0 16px;{}text-align:{};\">{}</p>",
        font(FONT_FAMILY, 15, round(15.0 * 1.6), 400, ink),
        align.css(),
        escape_html(text)
    )
}

pub(super) fn small(text: &str, align: Align, ink: &str) -> String {
    format!(
        "<div style=\"{}text-align:{};\">{}</div>",
        font(FONT_FAMILY, 13, 20, 400, ink),
        align.css(),
        escape_html(text)
    )
}

pub(super) fn mascot(width: u32, align: Align) -> String {
    let height = round(f64::from(width * MASCOT_SIZE.1) / f64::from(MASCOT_SIZE.0));
    let margin = if align == Align::Center {
        "0 auto"
    } else {
        "0"
    };
    format!(
        "<img src=\"cid:{CID_MASCOT}\" width=\"{width}\" height=\"{height}\" alt=\"Slatepencil\" style=\"display:block;margin:{margin};border:0;width:{width}px;height:auto;max-width:100%;\">"
    )
}

/// The `Button` of the design system as a solid accent button, 48px tall, with an Outlook fallback.
pub(super) fn button(label: &str, url: &str) -> String {
    let units = u32::try_from(label.encode_utf16().count()).unwrap_or(u32::MAX);
    let width = units.saturating_mul(9).saturating_add(space(10));
    let href = escape_html(url);
    let face = format!(
        "font-family:{FONT_FAMILY};font-size:16px;line-height:46px;font-weight:500;color:{};",
        color::INVERTED
    );
    let label = escape_html(label);
    table(
        &format!(
            "<tr><td align=\"center\" style=\"padding:0;\">\n        <!--[if mso]><v:roundrect xmlns:v=\"urn:schemas-microsoft-com:vml\" xmlns:w=\"urn:schemas-microsoft-com:office:word\" href=\"{href}\" style=\"height:48px;v-text-anchor:middle;width:{width}px;\" fillcolor=\"{}\" arcsize=\"17%\" stroke=\"f\"><w:anchorlock/><center style=\"{face}text-align:center;\">{label}</center></v:roundrect><![endif]-->\n        <!--[if !mso]><!--><a class=\"btn\" href=\"{href}\" target=\"_blank\" style=\"display:inline-block;box-sizing:border-box;height:48px;padding:0 {}px;background:{};border:1px solid rgba(0,0,0,0.04);{}{face}text-align:center;text-decoration:none;white-space:nowrap;-webkit-text-size-adjust:none;\">{label}</a><!--<![endif]-->\n      </td></tr>",
            color::ACCENT_SOLID,
            space(5),
            color::ACCENT_SOLID,
            corners(Corner::Md)
        ),
        "align=\"center\"",
        "",
    )
}

pub(super) fn fallback_link(url: &str, ink: &str, link_color: &str) -> String {
    let url = escape_html(url);
    format!(
        "<div style=\"{}text-align:center;\">If the button does not open, paste this link into your browser:<br><a href=\"{url}\" style=\"color:{link_color};word-break:break-all;text-decoration:none;\">{url}</a></div>",
        font(FONT_FAMILY, 12, 18, 400, ink)
    )
}

pub(super) fn badge(number: usize) -> String {
    table(
        &format!(
            "<tr><td align=\"center\" width=\"32\" height=\"32\" bgcolor=\"{}\" style=\"width:32px;height:32px;background:{};border-radius:{}px;{}\">{number}</td></tr>",
            color::INK,
            color::INK,
            radius::PILL,
            font(FONT_FAMILY, 14, 32, 700, color::INVERTED)
        ),
        "",
        "",
    )
}

pub(super) fn closing(lines: &[String], background: &str, ink: &str) -> String {
    let body: String = lines
        .iter()
        .map(|line| {
            format!(
                "<p style=\"margin:0 0 12px;{}\">{}</p>",
                font(FONT_FAMILY, 13, 20, 400, ink),
                escape_html(line)
            )
        })
        .collect::<Vec<String>>()
        .concat();
    band(
        &body,
        background,
        &format!("{}px {}px {}px", space(10), space(10), space(7)),
    )
}

pub(super) fn footer(home_url: &str, year: u16) -> String {
    let centred = format!(
        "{}text-align:center;",
        font(FONT_FAMILY, 12, 20, 400, color::INK)
    );
    [
        spacer(32),
        row(
            &format!(
                "<a href=\"{}\" style=\"color:{};text-decoration:none;\">Open Slatepencil</a>",
                escape_html(home_url),
                color::INK
            ),
            &centred,
        ),
        spacer(16),
        row(
            &format!(
                "Slatepencil, the school ERP by ONEDOT.<br>© {year} ONEDOT. All rights reserved."
            ),
            &centred,
        ),
        spacer(20),
        row(
            "You received this email because someone used this address with Slatepencil.",
            &format!(
                "padding:0 24px;{}text-align:center;",
                font(FONT_FAMILY, 10, 16, 400, color::MUTED)
            ),
        ),
        spacer(40),
    ]
    .concat()
}
