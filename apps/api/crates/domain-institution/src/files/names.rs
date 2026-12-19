//! Names: the one a person gave a file, where the bytes are kept, how a download is headed, and
//! the address a stored picture is read from.

use std::sync::LazyLock;

use domain_core::text::{cut_utf16, is_js_space};
use regex::Regex;

use super::codec::encode_uri_component;

/// The ending of a name, lower case (`dot > 0 ? slice(dot + 1).toLowerCase() : ""`).
pub(super) fn extension_of(name: &str) -> String {
    match name.rfind('.') {
        Some(dot) if dot > 0 => name.get(dot + 1..).unwrap_or_default().to_lowercase(),
        _ => String::new(),
    }
}

fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

/// `text.slice(0, end)` counted in UTF-16 units; a negative `end` counts from the back.
fn slice_to(text: &str, end: i64) -> String {
    let length = i64::try_from(units(text)).unwrap_or(i64::MAX);
    let end = if end < 0 { (length + end).max(0) } else { end };
    cut_utf16(text, usize::try_from(end).unwrap_or(0))
}

/// The name a person gave the file, kept readable but safe to show and to put in a header: the
/// folder is dropped, control characters and `"<>|?*:` removed, runs of spaces made one, leading
/// dots taken off, and a name over 120 units cut so that its ending stays.
///
/// # Differs from the legacy
///
/// The legacy cut by UTF-16 unit and could leave half of a character; here a character that does
/// not fit whole is dropped.
///
/// ```
/// use domain_institution::files::clean_file_name;
///
/// assert_eq!(clean_file_name("C:\\Users\\me\\Birth certificate.pdf"), "Birth certificate.pdf");
/// assert_eq!(clean_file_name("a\"b<c>d|e?.pdf"), "abcde.pdf");
/// assert_eq!(clean_file_name("...hidden.pdf"), "hidden.pdf");
/// let long = clean_file_name(&format!("{}.pdf", "a".repeat(300)));
/// assert_eq!((long.len(), long.ends_with(".pdf")), (120, true));
/// ```
#[must_use]
pub fn clean_file_name(input: &str) -> String {
    let base = input.rsplit(['\\', '/']).next().unwrap_or_default();
    let kept: String = base
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '"' | '<' | '>' | '|' | '?' | '*' | ':'))
        .collect();
    let mut spaced = String::with_capacity(kept.len());
    let mut in_space = false;
    for c in kept.chars() {
        if is_js_space(c) {
            if !in_space {
                spaced.push(' ');
            }
            in_space = true;
        } else {
            spaced.push(c);
            in_space = false;
        }
    }
    let name = spaced
        .trim_matches(is_js_space)
        .trim_start_matches('.')
        .to_owned();
    if units(&name) <= 120 {
        return name;
    }
    let extension = match name.rfind('.') {
        Some(dot) if dot > 0 => name.get(dot..).unwrap_or_default(),
        _ => "",
    };
    let end = 120 - i64::try_from(units(extension)).unwrap_or(i64::MAX);
    format!("{}{extension}", slice_to(&name, end))
}

/// Where the bytes go in the bucket: scoped by institution and record, never by the sender's name
/// alone. `unique` is a fresh UUID the caller drew.
///
/// ```
/// use domain_institution::files::storage_key;
///
/// assert_eq!(
///     storage_key("w1", "student", "s1", "Birth certificate.pdf", "u-1"),
///     "workspaces/w1/records/student/s1/u-1-Birth_certificate.pdf"
/// );
/// ```
#[must_use]
pub fn storage_key(
    workspace_id: &str,
    target_type: &str,
    target_id: &str,
    name: &str,
    unique: &str,
) -> String {
    let mut safe = String::with_capacity(name.len());
    let mut in_run = false;
    for c in name.chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
            safe.push(c);
            in_run = false;
        } else if !in_run {
            safe.push('_');
            in_run = true;
        }
    }
    let skip = safe.len().saturating_sub(80);
    let tail = safe.get(skip..).unwrap_or_default();
    format!("workspaces/{workspace_id}/records/{target_type}/{target_id}/{unique}-{tail}")
}

/// A `Content-Disposition` value that keeps the real name, also when it holds accents or other
/// scripts. Each UTF-16 unit outside printable ASCII becomes one `_`, as the legacy counted them.
///
/// ```
/// use domain_institution::files::attachment_header;
///
/// assert_eq!(
///     attachment_header("report.pdf"),
///     "attachment; filename=\"report.pdf\"; filename*=UTF-8''report.pdf"
/// );
/// assert!(attachment_header("a\"b😀.pdf").starts_with("attachment; filename=\"a_b__.pdf\";"));
/// ```
#[must_use]
pub fn attachment_header(name: &str) -> String {
    let mut ascii = String::with_capacity(name.len());
    for c in name.chars() {
        if (' '..='~').contains(&c) && c != '"' && c != '\\' {
            ascii.push(c);
        } else {
            for _ in 0..c.len_utf16() {
                ascii.push('_');
            }
        }
    }
    format!(
        "attachment; filename=\"{ascii}\"; filename*=UTF-8''{}",
        encode_uri_component(name)
    )
}

static SUPABASE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"https?://([^.]+)\.storage\.supabase\.co").ok());

/// The address a stored file is read from. Supabase serves its buckets from a project address, and
/// anything else (an S3-compatible store) from the endpoint itself.
///
/// ```
/// use domain_institution::files::public_url_of;
///
/// assert_eq!(public_url_of("http://s3.local:9000", "assets", "a/b.png"), "http://s3.local:9000/assets/a/b.png");
/// assert_eq!(
///     public_url_of("https://abc.storage.supabase.co/storage/v1/s3", "assets", "a.png"),
///     "https://abc.supabase.co/storage/v1/object/public/assets/a.png"
/// );
/// ```
#[must_use]
pub fn public_url_of(endpoint: &str, bucket: &str, key: &str) -> String {
    let project = SUPABASE
        .as_ref()
        .and_then(|re| re.captures(endpoint))
        .and_then(|caps| caps.get(1))
        .map(|m| m.as_str());
    match project {
        Some(project) => {
            format!("https://{project}.supabase.co/storage/v1/object/public/{bucket}/{key}")
        }
        None => format!("{endpoint}/{bucket}/{key}"),
    }
}
