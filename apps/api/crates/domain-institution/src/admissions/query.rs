//! What a list of applicants is asked to show: the words of its filters read the way the legacy
//! read them, and the order it is sorted in.

use domain_core::text::{cut_utf16, is_js_space};

/// Every way an enquiry can reach the institution.
pub const SOURCES: [&str; 6] = [
    "walk-in", "phone", "website", "referral", "campaign", "other",
];

fn words(raw: Option<&str>) -> Vec<&str> {
    raw.unwrap_or_default()
        .split(',')
        .map(|word| word.trim_matches(is_js_space))
        .collect()
}

/// The words of a comma-separated stage filter that name a real stage, in the order of the road;
/// the rest are ignored.
///
/// ```
/// use domain_institution::admissions::stages_in;
///
/// assert_eq!(stages_in(Some("accepted, nonsense,enquiry")), ["enquiry", "accepted"]);
/// assert!(stages_in(None).is_empty());
/// ```
#[must_use]
pub fn stages_in(raw: Option<&str>) -> Vec<&'static str> {
    let wanted = words(raw);
    super::STAGES
        .into_iter()
        .filter(|stage| wanted.contains(stage))
        .collect()
}

/// The words of a comma-separated source filter that name a real source, in the order of
/// [`SOURCES`]; the rest are ignored.
///
/// ```
/// use domain_institution::admissions::sources_in;
///
/// assert_eq!(sources_in(Some("phone,walk-in,x")), ["walk-in", "phone"]);
/// ```
#[must_use]
pub fn sources_in(raw: Option<&str>) -> Vec<&'static str> {
    let wanted = words(raw);
    SOURCES
        .into_iter()
        .filter(|source| wanted.contains(source))
        .collect()
}

/// The owner queue an inbox asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OwnerQueue {
    /// Anything else keeps everyone's leads.
    Everyone,
    /// Whoever is asking.
    Mine,
    /// Nobody's yet.
    Unassigned,
    /// One member's alone, by the id as typed.
    Member(String),
}

fn is_hyphenated_uuid(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 36
        && b.iter().enumerate().all(|(i, c)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                *c == b'-'
            } else {
                c.is_ascii_hexdigit()
            }
        })
}

/// The owner queue a filter word names: `mine`, `unassigned`, or one member's id.
///
/// ```
/// use domain_institution::admissions::{OwnerQueue, owner_queue};
///
/// assert_eq!(owner_queue(Some(" mine ")), OwnerQueue::Mine);
/// assert_eq!(owner_queue(Some("somebody")), OwnerQueue::Everyone);
/// ```
#[must_use]
pub fn owner_queue(owner: Option<&str>) -> OwnerQueue {
    let wanted = owner.unwrap_or_default().trim_matches(is_js_space);
    match wanted {
        "mine" => OwnerQueue::Mine,
        "unassigned" => OwnerQueue::Unassigned,
        id if is_hyphenated_uuid(id) => OwnerQueue::Member(id.to_owned()),
        _ => OwnerQueue::Everyone,
    }
}

/// What was typed into the search box of a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplicantSearch {
    /// The text, trimmed and cut to 80 UTF-16 units.
    pub text: String,
    /// The digits of the text when there are enough of them to compare as a phone number: a number
    /// is kept as digits, but people type it with spaces, dashes and a `+`.
    pub digits: Option<String>,
}

/// The digits of what was typed (`replace(/\D/g, "")`).
fn digits_of(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

/// Reads the search box; `None` when nothing was typed.
///
/// ```
/// use domain_institution::admissions::applicant_search;
///
/// let s = applicant_search(Some(" +91 98765-43210 ")).unwrap();
/// assert_eq!(s.digits.as_deref(), Some("919876543210"));
/// assert_eq!(applicant_search(Some("  ")), None);
/// ```
#[must_use]
pub fn applicant_search(typed: Option<&str>) -> Option<ApplicantSearch> {
    let text = cut_utf16(typed.unwrap_or_default().trim_matches(is_js_space), 80);
    if text.is_empty() {
        return None;
    }
    let digits = digits_of(&text);
    Some(ApplicantSearch {
        digits: (digits.chars().count() >= 3).then_some(digits),
        text,
    })
}

/// How few digits a typed phone number must hold before it is worth matching as a duplicate.
const MIN_MATCH_DIGITS: usize = 7;

/// What a possible duplicate must share with a new enquiry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Matches {
    /// The typed digits, to be found inside a stored number (people write the same number with and
    /// without a country code).
    pub digits: Option<String>,
    /// The very same address, lower-cased.
    pub email: Option<String>,
}

/// Reads the phone number and address of a new enquiry; `None` when neither is worth matching.
///
/// ```
/// use domain_institution::admissions::match_terms;
///
/// assert!(match_terms(Some("12345"), Some("  ")).is_none());
/// let m = match_terms(Some("98765 43210"), Some(" A@B.CO ")).unwrap();
/// assert_eq!((m.digits.as_deref(), m.email.as_deref()), (Some("9876543210"), Some("a@b.co")));
/// ```
#[must_use]
pub fn match_terms(phone: Option<&str>, email: Option<&str>) -> Option<Matches> {
    let digits = digits_of(phone.unwrap_or_default());
    let address = email
        .unwrap_or_default()
        .trim_matches(is_js_space)
        .to_lowercase();
    let found = Matches {
        digits: (digits.chars().count() >= MIN_MATCH_DIGITS).then_some(digits),
        email: (!address.is_empty()).then_some(address),
    };
    (found.digits.is_some() || found.email.is_some()).then_some(found)
}

/// The keys a list of applicants can be ordered by.
pub const SORT_KEYS: [&str; 8] = [
    "name", "stage", "class", "source", "enquired", "applied", "phone", "recent",
];

/// A key a list can be ordered by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderKey {
    /// First name, then last.
    Name,
    /// Along the road an application takes.
    Stage,
    /// The group applied for.
    Class,
    /// Where the enquiry came from.
    Source,
    /// The day of the enquiry.
    Enquired,
    /// The day the application was made.
    Applied,
    /// The phone number.
    Phone,
    /// When the record was made.
    Recent,
}

/// An order and its direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    /// What to order by.
    pub key: OrderKey,
    /// Largest or latest first.
    pub descending: bool,
}

/// Reads `name`, `-enquired` and the like. Anything else is the plain A to Z order. The key
/// `recent` has always meant newest first, so asking for it the other way round is oldest first.
///
/// ```
/// use domain_institution::admissions::{OrderKey, read_sort};
///
/// let order = read_sort(Some("-enquired"));
/// assert_eq!((order.key, order.descending), (OrderKey::Enquired, true));
/// assert_eq!(read_sort(Some("recent")).descending, true);
/// assert_eq!(read_sort(Some("nonsense")).key, OrderKey::Name);
/// ```
#[must_use]
pub fn read_sort(raw: Option<&str>) -> Order {
    let text = raw.unwrap_or_default();
    let (descending, word) = text
        .strip_prefix('-')
        .map_or((false, text), |rest| (true, rest));
    let key = match word {
        "stage" => OrderKey::Stage,
        "class" => OrderKey::Class,
        "source" => OrderKey::Source,
        "enquired" => OrderKey::Enquired,
        "applied" => OrderKey::Applied,
        "phone" => OrderKey::Phone,
        "recent" => OrderKey::Recent,
        "name" => OrderKey::Name,
        _ => {
            return Order {
                key: OrderKey::Name,
                descending: false,
            };
        }
    };
    Order {
        key,
        descending: if key == OrderKey::Recent {
            !descending
        } else {
            descending
        },
    }
}
