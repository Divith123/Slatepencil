//! Where a person's pictures are kept, which addresses count as theirs, and how a picture sent as
//! a data URL is read.

use std::sync::LazyLock;

use regex::Regex;

use crate::files::node_base64;

/// Pictures are shown small and sent with the people in every list, so they are kept small too.
pub const PICTURE_MAX_BYTES: usize = 1024 * 1024;

/// A picture that may be stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    /// `image/png`, `image/jpeg` or `image/webp`.
    pub content_type: &'static str,
    /// The picture itself.
    pub bytes: Vec<u8>,
}

/// The folder of the person's pictures in the bucket.
///
/// ```
/// assert_eq!(domain_institution::profile::picture_folder("u1"), "users/u1/avatar");
/// ```
#[must_use]
pub fn picture_folder(user_id: &str) -> String {
    format!("users/{user_id}/avatar")
}

/// The key a new picture is stored under. A fresh name each time, so a browser never shows the
/// last one.
///
/// ```
/// use domain_institution::profile::picture_key;
///
/// assert_eq!(picture_key("u1", "image/jpeg", "x"), "users/u1/avatar/x.jpg");
/// assert_eq!(picture_key("u1", "image/gif", "x"), "users/u1/avatar/x.png");
/// ```
#[must_use]
pub fn picture_key(user_id: &str, content_type: &str, id: &str) -> String {
    let extension = match content_type {
        "image/jpeg" => "jpg",
        "image/webp" => "webp",
        _ => "png",
    };
    format!("{}/{id}.{extension}", picture_folder(user_id))
}

static OWN_NAME: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9-]+\.(?:png|jpg|webp)$").ok());

/// Whether `url` is the address of a picture stored for this person. `public_url` turns a stored
/// key into an address; the folder is compared as a whole path, so `users/u1/avatar-evil` and
/// `users/u10/avatar` do not pass for `users/u1/avatar`.
///
/// ```
/// use domain_institution::profile::is_own_picture;
///
/// let public = |key: &str| format!("https://cdn/{key}");
/// assert!(is_own_picture("https://cdn/users/u1/avatar/a-1.png", "u1", &public));
/// assert!(!is_own_picture("https://cdn/users/u10/avatar/a.png", "u1", &public));
/// assert!(!is_own_picture("https://cdn/users/u1/avatar/../x.png", "u1", &public));
/// ```
#[must_use]
pub fn is_own_picture(url: &str, user_id: &str, public_url: &dyn Fn(&str) -> String) -> bool {
    let base = format!("{}/", public_url(&picture_folder(user_id)));
    url.strip_prefix(&base)
        .is_some_and(|rest| OWN_NAME.as_ref().is_some_and(|re| re.is_match(rest)))
}

/// The storage key behind one of this person's picture addresses, so the file can be removed.
///
/// ```
/// use domain_institution::profile::key_of_own_picture;
///
/// let public = |key: &str| format!("https://cdn/{key}");
/// assert_eq!(
///     key_of_own_picture("https://cdn/users/u1/avatar/a.webp", "u1", &public).as_deref(),
///     Some("users/u1/avatar/a.webp")
/// );
/// assert_eq!(key_of_own_picture("https://evil/a.png", "u1", &public), None);
/// ```
#[must_use]
pub fn key_of_own_picture(
    url: &str,
    user_id: &str,
    public_url: &dyn Fn(&str) -> String,
) -> Option<String> {
    if !is_own_picture(url, user_id, public_url) {
        return None;
    }
    url.strip_prefix(&public_url("")).map(str::to_owned)
}

static PICTURE_URL: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^data:([a-z]+/[a-z0-9.+-]+);base64,([A-Za-z0-9+/]+={0,2})$").ok()
});

fn starts_like(content_type: &str, bytes: &[u8]) -> bool {
    match content_type {
        "image/png" => bytes.starts_with(&[137, 80, 78, 71, 13, 10, 26, 10]),
        "image/jpeg" => bytes.starts_with(&[0xff, 0xd8, 0xff]),
        _ => bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP".as_slice()),
    }
}

/// Reads a picture sent as a data URL. Only the three formats a browser draws everywhere are
/// taken: an SVG can carry script, and a GIF can be huge. The size is the size of the picture
/// itself, not of the text that carries it, and the bytes must begin the way the claimed type
/// does, so a file renamed to look like an image is refused.
///
/// # Errors
///
/// The sentence for the person.
///
/// ```
/// use domain_institution::profile::read_picture;
///
/// let png = "data:image/png;base64,iVBORw0KGgoAAAA=";
/// assert_eq!(read_picture(png).unwrap().content_type, "image/png");
/// assert_eq!(read_picture("x").unwrap_err(), "That is not a picture.");
/// assert_eq!(
///     read_picture("data:image/gif;base64,R0lGOA==").unwrap_err(),
///     "Use a PNG, JPEG or WebP picture."
/// );
/// ```
pub fn read_picture(data_url: &str) -> Result<Picture, String> {
    let caps = PICTURE_URL
        .as_ref()
        .and_then(|re| re.captures(data_url))
        .ok_or_else(|| "That is not a picture.".to_owned())?;
    let claimed = caps.get(1).map_or("", |m| m.as_str());
    let content_type = ["image/png", "image/jpeg", "image/webp"]
        .into_iter()
        .find(|t| *t == claimed)
        .ok_or_else(|| "Use a PNG, JPEG or WebP picture.".to_owned())?;
    let bytes = node_base64(caps.get(2).map_or("", |m| m.as_str()));
    if bytes.is_empty() {
        return Err("That picture is empty.".to_owned());
    }
    if bytes.len() > PICTURE_MAX_BYTES {
        return Err("That picture is over 1 MB. Choose a smaller one.".to_owned());
    }
    if starts_like(content_type, &bytes) {
        Ok(Picture {
            content_type,
            bytes,
        })
    } else {
        Err("That file is not really a picture.".to_owned())
    }
}
