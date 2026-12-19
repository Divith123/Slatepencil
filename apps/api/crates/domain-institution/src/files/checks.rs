//! Whether these bytes may be kept under this name, and as what.

use super::names::extension_of;

/// The most bytes one file may hold.
pub const FILE_MAX_BYTES: usize = 10 * 1024 * 1024;

const ZIP: &[&[u8]] = &[&[0x50, 0x4b, 0x03, 0x04]];
const OLE: &[&[u8]] = &[&[0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1]];

/// One kind of file that can be attached: the type it is served as and the first bytes the real
/// thing starts with (a file whose name lies fails this).
struct Kind {
    extension: &'static str,
    content_type: &'static str,
    magic: &'static [&'static [u8]],
}

/// What can be attached: documents and pictures a school keeps on a student. Nothing that runs.
/// The order is the order the legacy listed them in its refusal.
const KINDS: [Kind; 14] = [
    Kind {
        extension: "pdf",
        content_type: "application/pdf",
        magic: &[&[0x25, 0x50, 0x44, 0x46]],
    },
    Kind {
        extension: "png",
        content_type: "image/png",
        magic: &[&[0x89, 0x50, 0x4e, 0x47]],
    },
    Kind {
        extension: "jpg",
        content_type: "image/jpeg",
        magic: &[&[0xff, 0xd8, 0xff]],
    },
    Kind {
        extension: "jpeg",
        content_type: "image/jpeg",
        magic: &[&[0xff, 0xd8, 0xff]],
    },
    Kind {
        extension: "gif",
        content_type: "image/gif",
        magic: &[&[0x47, 0x49, 0x46, 0x38]],
    },
    Kind {
        extension: "webp",
        content_type: "image/webp",
        magic: &[&[0x52, 0x49, 0x46, 0x46]],
    },
    Kind {
        extension: "doc",
        content_type: "application/msword",
        magic: OLE,
    },
    Kind {
        extension: "xls",
        content_type: "application/vnd.ms-excel",
        magic: OLE,
    },
    Kind {
        extension: "ppt",
        content_type: "application/vnd.ms-powerpoint",
        magic: OLE,
    },
    Kind {
        extension: "docx",
        content_type: "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        magic: ZIP,
    },
    Kind {
        extension: "xlsx",
        content_type: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        magic: ZIP,
    },
    Kind {
        extension: "pptx",
        content_type: "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        magic: ZIP,
    },
    Kind {
        extension: "txt",
        content_type: "text/plain; charset=utf-8",
        magic: &[],
    },
    Kind {
        extension: "csv",
        content_type: "text/csv; charset=utf-8",
        magic: &[],
    },
];

/// The endings a file may have, as the legacy listed them.
pub const ALLOWED_EXTENSIONS: [&str; 14] = [
    "pdf", "png", "jpg", "jpeg", "gif", "webp", "doc", "xls", "ppt", "docx", "xlsx", "pptx", "txt",
    "csv",
];

/// The answer to "may this be kept?".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileCheck {
    /// It may, and this is the type it is served as.
    Ok(&'static str),
    /// It may not, and this is why, for the person.
    Refused(String),
}

/// Whether these bytes may be kept under this name, and as what. The name's ending decides the
/// type, not the sender.
///
/// ```
/// use domain_institution::files::{FileCheck, check_file};
///
/// assert_eq!(check_file("report.pdf", b"%PDF-1"), FileCheck::Ok("application/pdf"));
/// assert!(matches!(check_file("run.exe", b"MZ"), FileCheck::Refused(_)));
/// assert_eq!(
///     check_file("fake.pdf", b"MZ\x90\0"),
///     FileCheck::Refused("That file is not what its name says it is.".into())
/// );
/// ```
#[must_use]
pub fn check_file(name: &str, bytes: &[u8]) -> FileCheck {
    if name.is_empty() {
        return FileCheck::Refused("The file needs a name.".to_owned());
    }
    let extension = extension_of(name);
    let Some(kind) = KINDS.iter().find(|k| k.extension == extension) else {
        let listed: Vec<String> = ALLOWED_EXTENSIONS
            .iter()
            .map(|e| e.to_ascii_uppercase())
            .collect();
        return FileCheck::Refused(format!(
            "Files of that kind cannot be kept here. Use {}.",
            listed.join(", ")
        ));
    };
    if bytes.is_empty() {
        return FileCheck::Refused("That file is empty.".to_owned());
    }
    if bytes.len() > FILE_MAX_BYTES {
        return FileCheck::Refused(format!(
            "Files can be up to {} MB.",
            FILE_MAX_BYTES / 1024 / 1024
        ));
    }
    if !kind.magic.is_empty() && !kind.magic.iter().any(|head| bytes.starts_with(head)) {
        return FileCheck::Refused("That file is not what its name says it is.".to_owned());
    }
    if kind.content_type.starts_with("text/") && bytes.iter().take(4096).any(|b| *b == 0) {
        return FileCheck::Refused("That file is not plain text.".to_owned());
    }
    FileCheck::Ok(kind.content_type)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_listed_ending_has_a_kind_and_the_other_way_round() {
        let kinds: Vec<&str> = KINDS.iter().map(|k| k.extension).collect();
        assert_eq!(kinds, ALLOWED_EXTENSIONS);
    }

    #[test]
    fn a_name_without_an_ending_or_with_only_one_is_refused() {
        for name in ["noextension", ".pdf", "a."] {
            assert!(
                matches!(check_file(name, b"%PDF"), FileCheck::Refused(_)),
                "{name}"
            );
        }
    }

    #[test]
    fn text_with_a_zero_byte_in_its_first_4096_is_not_text() {
        assert!(
            matches!(check_file("a.txt", b"h\0i"), FileCheck::Refused(m) if m.contains("plain text"))
        );
        let mut late = vec![b'a'; 5000];
        late[4500] = 0;
        assert_eq!(
            check_file("a.csv", &late),
            FileCheck::Ok("text/csv; charset=utf-8")
        );
    }

    #[test]
    fn a_file_over_the_limit_is_refused_in_megabytes() {
        let mut big = vec![0u8; FILE_MAX_BYTES + 1];
        big[..4].copy_from_slice(b"%PDF");
        assert_eq!(
            check_file("big.pdf", &big),
            FileCheck::Refused("Files can be up to 10 MB.".into())
        );
        big.truncate(FILE_MAX_BYTES);
        assert_eq!(
            check_file("big.pdf", &big),
            FileCheck::Ok("application/pdf")
        );
    }
}
