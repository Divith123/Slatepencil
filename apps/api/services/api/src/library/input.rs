//! The library's request bodies and query strings, judged as `library.dto.ts` declared them.
//! `tests/parity/campus/library_dto.rs` holds each one to the legacy pipe on seeded input.

use api_contract::ApiError;
use domain_campus::library::{BOOK_CATEGORIES, BookInput};
use serde_json::Value;

use crate::http::{
    Check, Checked, Declared, PAGE_RULES, Params, Rule, SEARCH_RULE, Test, check, query_object,
};

const fn optional(checks: &'static [Check]) -> Declared<'static> {
    Declared {
        optional: true,
        trim: false,
        number: false,
        checks,
    }
}

const fn trimmed(checks: &'static [Check]) -> Declared<'static> {
    Declared {
        optional: true,
        trim: true,
        number: false,
        checks,
    }
}

/// `@Type(() => Number)` and the constraints after it.
const fn number(optional: bool, checks: &'static [Check]) -> Declared<'static> {
    Declared {
        optional,
        trim: false,
        number: true,
        checks,
    }
}

const TITLE: Declared<'static> = Declared {
    optional: false,
    trim: true,
    number: false,
    checks: &[
        Check::said(Test::IsString, "Give the book a title."),
        Check::said(Test::NotEmpty, "Give the book a title."),
        Check::said(Test::MaxLength(200), "Keep the title under 200 characters."),
    ],
};
const AUTHOR: Declared<'static> = trimmed(&[
    Check::new(Test::IsString),
    Check::said(
        Test::MaxLength(120),
        "Keep the author under 120 characters.",
    ),
]);
const ISBN: Declared<'static> = trimmed(&[
    Check::new(Test::IsString),
    Check::said(Test::MaxLength(20), "Keep the ISBN under 20 characters."),
]);
const CATEGORY: Declared<'static> = optional(&[Check::said(
    Test::IsIn(&BOOK_CATEGORIES),
    "Choose one of the categories.",
)]);
const COPIES: Declared<'static> = number(
    true,
    &[
        Check::said(Test::Int, "Copies must be a whole number."),
        Check::said(Test::Min(1), "The library must own at least one copy."),
        Check::said(Test::Max(9999), "Copies can be at most 9999."),
    ],
);

const BOOK: [(&str, Rule); 5] = [
    ("title", Rule::Declared(&TITLE)),
    ("author", Rule::Declared(&AUTHOR)),
    ("isbn", Rule::Declared(&ISBN)),
    ("category", Rule::Declared(&CATEGORY)),
    ("copiesTotal", Rule::Declared(&COPIES)),
];

const BOOK_ID: Declared<'static> = Declared {
    optional: false,
    trim: false,
    number: false,
    checks: &[Check::said(Test::Uuid, "Choose a book.")],
};
const STUDENT_ID: Declared<'static> = optional(&[Check::said(Test::Uuid, "Choose {a person}.")]);
const STAFF_ID: Declared<'static> =
    optional(&[Check::said(Test::Uuid, "Choose a member of staff.")]);
const ISSUE: [(&str, Rule); 3] = [
    ("bookId", Rule::Declared(&BOOK_ID)),
    ("studentId", Rule::Declared(&STUDENT_ID)),
    ("staffId", Rule::Declared(&STAFF_ID)),
];

const LOAN_DAYS_SAID: &str = "Days a book may stay out must be a whole number from 1 to 180.";
const FINE_SAID: &str = "The fine for each late day must be a whole number from 0 to 1000000.";
const MAX_LOANS_SAID: &str = "Books one person may hold must be a whole number from 1 to 50.";
const RENEWALS_SAID: &str = "Renewals must be a whole number from 0 to 10.";
const LOAN_DAYS: Declared<'static> = number(
    false,
    &[
        Check::said(Test::Int, LOAN_DAYS_SAID),
        Check::said(Test::Min(1), LOAN_DAYS_SAID),
        Check::said(Test::Max(180), LOAN_DAYS_SAID),
    ],
);
const FINE: Declared<'static> = number(
    false,
    &[
        Check::said(Test::Int, FINE_SAID),
        Check::said(Test::Min(0), FINE_SAID),
        Check::said(Test::Max(1_000_000), FINE_SAID),
    ],
);
const MAX_LOANS: Declared<'static> = number(
    false,
    &[
        Check::said(Test::Int, MAX_LOANS_SAID),
        Check::said(Test::Min(1), MAX_LOANS_SAID),
        Check::said(Test::Max(50), MAX_LOANS_SAID),
    ],
);
const RENEWALS: Declared<'static> = number(
    false,
    &[
        Check::said(Test::Int, RENEWALS_SAID),
        Check::said(Test::Min(0), RENEWALS_SAID),
        Check::said(Test::Max(10), RENEWALS_SAID),
    ],
);
const RULES: [(&str, Rule); 4] = [
    ("loanDays", Rule::Declared(&LOAN_DAYS)),
    ("finePerDay", Rule::Declared(&FINE)),
    ("maxLoans", Rule::Declared(&MAX_LOANS)),
    ("maxRenewals", Rule::Declared(&RENEWALS)),
];

const ID: Declared<'static> = Declared {
    optional: false,
    trim: false,
    number: false,
    checks: &[Check::said(Test::Uuid, "That is not a valid id.")],
};

const ANY_UUID: Declared<'static> = optional(&[Check::new(Test::Uuid)]);
const BOOK_CATEGORY_FILTER: Declared<'static> =
    optional(&[Check::new(Test::IsIn(&BOOK_CATEGORIES))]);
const BOOKS_QUERY: [(&str, Rule); 4] = [
    ("category", Rule::Declared(&BOOK_CATEGORY_FILTER)),
    PAGE_RULES[0],
    PAGE_RULES[1],
    SEARCH_RULE,
];

/// Where a loan can stand, as the loans list filters by it.
pub const LOAN_STATUSES: [&str; 3] = ["issued", "overdue", "returned"];
const STATUS_FILTER: Declared<'static> = optional(&[Check::new(Test::IsIn(&LOAN_STATUSES))]);
const LOANS_QUERY: [(&str, Rule); 7] = [
    ("status", Rule::Declared(&STATUS_FILTER)),
    ("bookId", Rule::Declared(&ANY_UUID)),
    ("studentId", Rule::Declared(&ANY_UUID)),
    ("staffId", Rule::Declared(&ANY_UUID)),
    PAGE_RULES[0],
    PAGE_RULES[1],
    SEARCH_RULE,
];

const KIND: Declared<'static> = optional(&[Check::new(Test::IsIn(&["student", "staff"]))]);
const BORROWER_SEARCH: Declared<'static> =
    trimmed(&[Check::new(Test::IsString), Check::new(Test::MaxLength(80))]);
const BORROWERS_QUERY: [(&str, Rule); 2] = [
    ("kind", Rule::Declared(&KIND)),
    ("q", Rule::Declared(&BORROWER_SEARCH)),
];

/// A book as it is added or changed (`BookBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn book_body(body: &Value) -> Result<Checked, ApiError> {
    check(body, &BOOK)
}

/// What [`book_body`] kept, as the shelf rules read it.
#[must_use]
pub fn book_input(checked: &Checked) -> BookInput {
    let text = |name: &str| checked.text(name).map(str::to_owned);
    BookInput {
        title: text("title").unwrap_or_default(),
        author: text("author"),
        isbn: text("isbn"),
        category: text("category"),
        copies_total: checked.whole("copiesTotal"),
    }
}

/// A copy going to a person (`IssueLoanDto`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn issue_body(body: &Value) -> Result<Checked, ApiError> {
    check(body, &ISSUE)
}

/// How the library lends (`LibraryRulesDto`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn rules_body(body: &Value) -> Result<Checked, ApiError> {
    check(body, &RULES)
}

/// One id in the body (`IdDto`).
///
/// # Errors
///
/// "That is not a valid id."
pub fn id_body(body: &Value) -> Result<Checked, ApiError> {
    check(body, &[("id", Rule::Declared(&ID))])
}

/// The books list's query string (`BooksQueryDto`), as an object for [`check`].
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn books_query(query: &Value) -> Result<Checked, ApiError> {
    check(query, &BOOKS_QUERY)
}

/// The loans list's query string (`LoansQueryDto`).
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn loans_query(query: &Value) -> Result<Checked, ApiError> {
    check(query, &LOANS_QUERY)
}

/// The borrower search's query string (`BorrowersQueryDto`).
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn borrowers_query(query: &Value) -> Result<Checked, ApiError> {
    check(query, &BORROWERS_QUERY)
}

/// A query string judged by `judge`.
pub(super) fn query(
    params: &Params,
    judge: fn(&Value) -> Result<Checked, ApiError>,
) -> Result<Checked, ApiError> {
    judge(&query_object(params))
}
