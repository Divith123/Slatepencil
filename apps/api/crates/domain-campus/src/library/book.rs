//! A title on the shelf: what a librarian may write about it and how many copies it has.

use domain_core::text::{collapse_spaces, cut_utf16, is_js_space};

/// The words a book may be filed under. An unknown word is refused, not guessed.
pub const BOOK_CATEGORIES: [&str; 5] = [
    "textbook",
    "reference",
    "fiction",
    "non-fiction",
    "competition",
];

/// What a request asked a book to be, already through the form's checks. `None` is "not sent".
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BookInput {
    /// The title as sent.
    pub title: String,
    /// The author as sent.
    pub author: Option<String>,
    /// The ISBN as sent.
    pub isbn: Option<String>,
    /// One of [`BOOK_CATEGORIES`].
    pub category: Option<String>,
    /// The copies the library owns, as sent.
    pub copies_total: Option<i64>,
}

/// A book's fields as they are stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookFields {
    /// Spaces collapsed.
    pub title: String,
    /// At most 120 UTF-16 units.
    pub author: String,
    /// At most 20 UTF-16 units.
    pub isbn: String,
    /// One of [`BOOK_CATEGORIES`].
    pub category: String,
    /// 1 to 9999.
    pub copies_total: i32,
}

/// What a book becomes when `wanted` is written over `existing` (or over nothing, for a new book).
///
/// As in the legacy: the title's spaces collapse; an author or ISBN that is not sent is cleared,
/// and one that is too long is cut; a category or a number of copies that is not sent (or not a
/// whole number from 1 to 9999) keeps what the book had, or `fiction` and one copy for a new book.
///
/// ```
/// use domain_campus::library::{BookInput, settle_book};
///
/// let wanted = BookInput { title: "  The   Hobbit ".into(), ..BookInput::default() };
/// let book = settle_book(None, &wanted).unwrap();
/// assert_eq!((book.title.as_str(), book.category.as_str(), book.copies_total), ("The Hobbit", "fiction", 1));
/// ```
///
/// # Errors
///
/// The sentence for a title that is empty or longer than 200 UTF-16 units once its spaces collapse.
pub fn settle_book(
    existing: Option<&BookFields>,
    wanted: &BookInput,
) -> Result<BookFields, &'static str> {
    let title = collapse_spaces(&wanted.title);
    if title.is_empty() {
        return Err("Give the book a title.");
    }
    if title.encode_utf16().count() > 200 {
        return Err("Keep the title under 200 characters.");
    }
    let cut = |text: &Option<String>, max: usize| {
        text.as_deref()
            .map_or_default(|t| cut_utf16(t.trim_matches(is_js_space), max))
    };
    let category = wanted
        .category
        .clone()
        .filter(|c| BOOK_CATEGORIES.contains(&c.as_str()))
        .or_else(|| existing.map(|b| b.category.clone()))
        .unwrap_or_else(|| "fiction".to_owned());
    let copies_total = wanted
        .copies_total
        .filter(|n| (1..=9999).contains(n))
        .and_then(|n| i32::try_from(n).ok())
        .or_else(|| existing.map(|b| b.copies_total))
        .unwrap_or(1);
    Ok(BookFields {
        title,
        author: cut(&wanted.author, 120),
        isbn: cut(&wanted.isbn, 20),
        category,
        copies_total,
    })
}

/// The copies on the shelf once a book is said to have `copies_total`, when `out` are lent.
///
/// ```
/// use domain_campus::library::copies_available;
///
/// assert_eq!(copies_available(5, 2), Ok(3));
/// assert_eq!(copies_available(1, 2).unwrap_err(), "2 copies are out, so the library cannot own fewer than 2.");
/// assert_eq!(copies_available(0, 1).unwrap_err(), "1 copy is out, so the library cannot own fewer than 1.");
/// ```
///
/// # Errors
///
/// The sentence when more copies are out than the book would own.
pub fn copies_available(copies_total: i32, out: i32) -> Result<i32, String> {
    if copies_total < out {
        let copies = if out == 1 { "copy is" } else { "copies are" };
        return Err(format!(
            "{out} {copies} out, so the library cannot own fewer than {out}."
        ));
    }
    Ok(copies_total - out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn existing() -> BookFields {
        BookFields {
            title: "Old".into(),
            author: "A".into(),
            isbn: "I".into(),
            category: "reference".into(),
            copies_total: 4,
        }
    }

    #[test]
    fn what_is_not_sent_keeps_or_clears_as_the_legacy_did() {
        let wanted = BookInput {
            title: "New".into(),
            category: Some("comics".into()),
            copies_total: Some(0),
            ..BookInput::default()
        };
        let book = settle_book(Some(&existing()), &wanted).unwrap();
        assert_eq!(
            (book.author.as_str(), book.isbn.as_str()),
            ("", ""),
            "an author or ISBN not sent is cleared"
        );
        assert_eq!(
            (book.category.as_str(), book.copies_total),
            ("reference", 4)
        );
        let sent = BookInput {
            title: "New".into(),
            author: Some(format!(" {} ", "a".repeat(130))),
            isbn: Some("9".repeat(25)),
            category: Some("textbook".into()),
            copies_total: Some(9999),
        };
        let book = settle_book(Some(&existing()), &sent).unwrap();
        assert_eq!((book.author.len(), book.isbn.len()), (120, 20));
        assert_eq!(
            (book.category.as_str(), book.copies_total),
            ("textbook", 9999)
        );
    }

    #[test]
    fn a_title_is_measured_after_its_spaces_collapse_in_utf16_units() {
        let blank = BookInput {
            title: " \n ".into(),
            ..BookInput::default()
        };
        assert_eq!(settle_book(None, &blank), Err("Give the book a title."));
        let emoji = BookInput {
            title: "😀".repeat(101),
            ..BookInput::default()
        };
        assert_eq!(
            settle_book(None, &emoji),
            Err("Keep the title under 200 characters.")
        );
        let fits = BookInput {
            title: format!("{}   {}", "a".repeat(99), "b".repeat(100)),
            ..BookInput::default()
        };
        assert_eq!(settle_book(None, &fits).unwrap().title.len(), 200);
    }
}
