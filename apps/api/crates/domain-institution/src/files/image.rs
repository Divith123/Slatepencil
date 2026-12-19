//! An image sent as a data URL: which formats are taken, and what an SVG may not hold.

use std::sync::LazyLock;

use regex::Regex;

use super::{
    checks::{FileCheck, check_file},
    codec::{decode_uri_component, node_base64},
};

/// An SVG is kept as sent, so it stays small (the web uploader's cap).
pub const SVG_MAX_BYTES: usize = 100 * 1024;

/// An image that may be stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageAsset {
    /// What it is served as.
    pub content_type: String,
    /// The ending of the key it is stored under.
    pub extension: &'static str,
    /// The picture itself.
    pub bytes: Vec<u8>,
}

/// JavaScript's `\s`, written out because the regex crate's differs (it has U+0085, lacks U+FEFF).
const WS_CHARS: &str = r"\t\n\x0B\x0C\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}";
const WS: &str = r"[\t\n\x0B\x0C\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}]";

/// A literal matched without regard to case the way a JavaScript `/i` pattern without `u` does:
/// ASCII letters only (so U+212A and U+017F are not `k` and `s`).
fn ci(literal: &str) -> String {
    literal
        .chars()
        .map(|c| {
            if c.is_ascii_alphabetic() {
                format!("[{}{}]", c.to_ascii_lowercase(), c.to_ascii_uppercase())
            } else if matches!(c, '<' | '!' | '?' | '/' | ':' | '&' | '#' | '-') {
                regex::escape(&c.to_string())
            } else {
                c.to_string()
            }
        })
        .collect()
}

static DATA_URL: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?s)^{}:([a-zA-Z]+/[a-zA-Z0-9.+-]+)((?:;[a-zA-Z-]+=[^;,]*)*)(;{})?,(.*)$",
        ci("data"),
        ci("base64")
    ))
    .ok()
});

static SVG_ROOT: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(&format!(
        r"^{WS}*(?:<\?{}[^>]*>{WS}*)?(?:<!--[\s\S]*?-->{WS}*)*(?:<!{} {}[^>\[]*>{WS}*)?<{}(?:{WS}|>)",
        ci("xml"),
        ci("doctype"),
        ci("svg"),
        ci("svg")
    ))
    .ok()
});

static SVG_ACTIVE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    let words = [
        ci("<script"),
        ci("<foreignObject"),
        ci("<iframe"),
        ci("<embed"),
        ci("<object"),
        ci("<!ENTITY"),
        format!(r#"[{WS_CHARS}/"']{}[a-zA-Z]+{WS}*="#, ci("on")),
        ci("javascript:"),
        "&#".to_owned(),
    ];
    Regex::new(&words.join("|")).ok()
});

/// Reads an image sent as a data URL. Raster formats must start with the signature of the type
/// they claim; an SVG must be an SVG document with nothing active in it. Every other type is
/// refused, so the bucket never serves markup a person chose.
///
/// # Errors
///
/// The sentence for the person.
///
/// ```
/// use domain_institution::files::read_image_data_url;
///
/// let png = "data:image/png;base64,iVBORw0KGgo=";
/// assert_eq!(read_image_data_url(png).unwrap().extension, "png");
/// assert_eq!(read_image_data_url("hello").unwrap_err(), "That is not a picture.");
/// let svg = "data:image/svg+xml,%3Csvg%20onload%3D%22x%22%3E";
/// assert!(read_image_data_url(svg).unwrap_err().contains("cannot be used as a logo"));
/// ```
pub fn read_image_data_url(data_url: &str) -> Result<ImageAsset, String> {
    let caps = DATA_URL
        .as_ref()
        .and_then(|re| re.captures(data_url))
        .ok_or_else(|| "That is not a picture.".to_owned())?;
    let group = |n: usize| caps.get(n).map_or("", |m| m.as_str());
    let content_type = group(1).to_ascii_lowercase();
    let is_base64 = caps.get(3).is_some();
    let payload = group(4);

    if content_type == "image/svg+xml" {
        return read_svg(&content_type, payload, is_base64);
    }
    let extension = match content_type.as_str() {
        "image/png" => "png",
        "image/jpeg" => "jpg",
        "image/webp" => "webp",
        "image/gif" => "gif",
        _ => return Err("Use a PNG, JPEG, WebP, GIF or SVG image.".to_owned()),
    };
    if !is_base64 {
        return Err("That is not a picture.".to_owned());
    }
    let bytes = node_base64(payload);
    match check_file(&format!("image.{extension}"), &bytes) {
        FileCheck::Ok(checked) => Ok(ImageAsset {
            content_type: checked.to_owned(),
            extension,
            bytes,
        }),
        FileCheck::Refused(message) => Err(message),
    }
}

fn read_svg(content_type: &str, payload: &str, is_base64: bool) -> Result<ImageAsset, String> {
    let text = if is_base64 {
        String::from_utf8_lossy(&node_base64(payload)).into_owned()
    } else {
        decode_uri_component(payload).ok_or_else(|| "That SVG could not be read.".to_owned())?
    };
    let bytes = text.clone().into_bytes();
    if bytes.is_empty() {
        return Err("That picture is empty.".to_owned());
    }
    if bytes.len() > SVG_MAX_BYTES {
        return Err("SVG files must be under 100KB. Export a PNG for larger artwork.".to_owned());
    }
    let rooted = SVG_ROOT.as_ref().is_some_and(|re| re.is_match(&text));
    let active = SVG_ACTIVE.as_ref().is_none_or(|re| re.is_match(&text));
    if !rooted || active {
        return Err("That SVG cannot be used as a logo. Export it as a PNG instead.".to_owned());
    }
    Ok(ImageAsset {
        content_type: content_type.to_owned(),
        extension: "svg",
        bytes,
    })
}
