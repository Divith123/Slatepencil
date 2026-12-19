//! The ledger's request bodies and query strings.
//!
//! The ledger is new: the legacy API has no ledger routes, so there is no DTO class to port. Each
//! field is declared with the decorators the legacy classes use for the same kinds of field
//! (`@Trim`, `@IsString`, `@IsNotEmpty`, `@MaxLength`, `@IsIn`, `@IsIsoDate`, `@Type(() => Number)`,
//! `@IsInt`, `@Min`, `@Max`, `@Matches`), judged by the shared pipe in `http::pipe`.
//! `parity/gen/ledger-dto.ts` writes the same classes out in TypeScript and runs them through the
//! legacy validation pipe; `tests/parity/finance/ledger_dto.rs` holds [`judged`] to its answers.
//!
//! The decorators check the *shape* of a day. Whether it is a day that exists (`2026-02-30`) is
//! decided after the pipe, in words, so a person never reaches the database with one.

use api_contract::ApiError;
use domain_finance::ledger::{AccountKind, LedgerError, check_ledger_date};
use serde_json::Value;

use crate::http::{
    Params,
    pipe::{Check, Kept, Prop, Test, check},
    query_object,
};

const KINDS: [&str; 5] = ["asset", "liability", "equity", "income", "expense"];

const CODE_SAID: &str = "Give the account a code.";
const NAME_SAID: &str = "Give the account a name.";
const CURRENCY_SAID: &str = "A currency is three capital letters, like USD.";
const WHY_SAID: &str = "Say why the entry is being corrected.";
const FROM_SAID: &str = "Choose a start date written as YYYY-MM-DD.";
const TO_SAID: &str = "Choose an end date written as YYYY-MM-DD.";
const AS_OF_SAID: &str = "Choose the day written as YYYY-MM-DD.";
const LEDGER_DATE_SAID: &str = "Choose the day the correction belongs to, written as YYYY-MM-DD.";

fn three_capitals(text: &str) -> bool {
    text.len() == 3 && text.bytes().all(|b| b.is_ascii_uppercase())
}

fn three_characters(text: &str) -> bool {
    text.chars().count() >= 3
}

static ACCOUNT: [Prop; 4] = [
    Prop::new(
        "code",
        &[
            Check::said(Test::MaxLength(32), "Keep the code under 32 characters."),
            Check::said(Test::IsString, CODE_SAID),
            Check::said(Test::NotEmpty, CODE_SAID),
        ],
    )
    .trim(),
    Prop::new(
        "name",
        &[
            Check::said(Test::MaxLength(120), "Keep the name under 120 characters."),
            Check::said(Test::IsString, NAME_SAID),
            Check::said(Test::NotEmpty, NAME_SAID),
        ],
    )
    .trim(),
    Prop::new(
        "kind",
        &[
            Check::said(
                Test::IsIn(&KINDS),
                "Choose asset, liability, equity, income or expense.",
            ),
            Check::said(Test::NotEmpty, "Choose what the account stands for."),
        ],
    ),
    Prop::new(
        "currency",
        &[Check::said(Test::Matches(three_capitals), CURRENCY_SAID)],
    )
    .optional()
    .blank_absent()
    .trim(),
];

static JOURNAL_QUERY: [Prop; 6] = [
    Prop::new(
        "afterSeq",
        &[
            Check::said(Test::Int, "afterSeq must be a whole number."),
            Check::said(Test::Min(0), "afterSeq cannot be negative."),
        ],
    )
    .optional()
    .number(),
    Prop::new("from", &[Check::said(Test::IsoDate, FROM_SAID)]).optional(),
    Prop::new("to", &[Check::said(Test::IsoDate, TO_SAID)]).optional(),
    Prop::new(
        "sourceType",
        &[
            Check::new(Test::IsString),
            Check::said(
                Test::MaxLength(64),
                "Keep the document kind under 64 characters.",
            ),
        ],
    )
    .optional()
    .trim(),
    Prop::new(
        "sourceId",
        &[
            Check::new(Test::IsString),
            Check::said(
                Test::MaxLength(128),
                "Keep the document id under 128 characters.",
            ),
        ],
    )
    .optional()
    .trim(),
    Prop::new(
        "limit",
        &[
            Check::said(Test::Int, "The page size must be a whole number."),
            Check::new(Test::Min(1)),
            Check::new(Test::Max(200)),
        ],
    )
    .optional()
    .number(),
];

static TRIAL_QUERY: [Prop; 1] =
    [Prop::new("asOf", &[Check::said(Test::IsoDate, AS_OF_SAID)]).optional()];

static REVERSAL: [Prop; 2] = [
    Prop::new(
        "reason",
        &[
            Check::said(Test::Matches(three_characters), WHY_SAID),
            Check::said(
                Test::MaxLength(200),
                "Keep the reason under 200 characters.",
            ),
            Check::said(Test::IsString, WHY_SAID),
            Check::said(Test::NotEmpty, WHY_SAID),
        ],
    )
    .trim(),
    Prop::new(
        "ledgerDate",
        &[Check::said(Test::IsoDate, LEDGER_DATE_SAID)],
    )
    .optional(),
];

/// A new account (`code`, `name`, `kind`, `currency?`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(super) fn account_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &ACCOUNT)
}

/// Judges `body` as the named input and returns what the pipe kept, as JSON. For the parity test.
///
/// `dto` is `account`, `journalQuery`, `trialQuery` or (anything else) `reversal`.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn judged(dto: &str, body: &Value) -> Result<Value, ApiError> {
    match dto {
        "account" => account_body(body),
        "journalQuery" => check(body, &JOURNAL_QUERY),
        "trialQuery" => check(body, &TRIAL_QUERY),
        _ => check(body, &REVERSAL),
    }
    .map(Kept::into_value)
}

/// The words for a rule a typed account text broke after the pipe let it through.
#[must_use]
pub(super) fn account_problem(error: &LedgerError) -> ApiError {
    ApiError::invalid(match error {
        LedgerError::BadCharacter { field } if field.contains("code") => {
            "A code can use letters, digits and . _ : - only."
        }
        LedgerError::BadCharacter { .. } => "The name cannot contain control characters.",
        LedgerError::BadCurrency => CURRENCY_SAID,
        LedgerError::TooLong { field, .. } if field.contains("code") => {
            "Keep the code under 32 characters."
        }
        LedgerError::TooLong { .. } => "Keep the name under 120 characters.",
        _ => "Those values are not allowed.",
    })
}

/// The kind of an account, from a word [`account_body`] has already checked.
#[must_use]
pub(super) fn kind_of(word: &str) -> Option<AccountKind> {
    AccountKind::parse(word)
}

/// What a journal list asks for.
#[derive(Debug, Default)]
pub(super) struct JournalFilter {
    /// Entries after this posting number.
    pub after_seq: i64,
    /// Entries from this day on.
    pub from: Option<String>,
    /// Entries up to this day.
    pub to: Option<String>,
    /// Entries about this kind of document.
    pub source_type: Option<String>,
    /// Entries about this document.
    pub source_id: Option<String>,
    /// How many entries, 1 to 200.
    pub limit: i64,
}

/// A day the pipe let through, if it is a day that exists.
fn real_day(kept: &Kept, name: &str, said: &str) -> Result<Option<String>, ApiError> {
    let Some(text) = kept.text(name) else {
        return Ok(None);
    };
    check_ledger_date(text).map_err(|_| ApiError::invalid(said))?;
    Ok(Some(text.to_owned()))
}

/// The journal list's query string.
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub(super) fn journal_filter(params: &Params) -> Result<JournalFilter, ApiError> {
    let kept = check(&query_object(params), &JOURNAL_QUERY)?;
    let text = |name: &str| {
        kept.text(name)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    };
    Ok(JournalFilter {
        after_seq: kept.whole("afterSeq").unwrap_or(0),
        from: real_day(&kept, "from", FROM_SAID)?,
        to: real_day(&kept, "to", TO_SAID)?,
        source_type: text("sourceType"),
        source_id: text("sourceId"),
        limit: kept.whole("limit").unwrap_or(50),
    })
}

/// The trial balance's `asOf` day, when one was sent.
///
/// # Errors
///
/// 400 for text that is not a real day written `YYYY-MM-DD`.
pub(super) fn as_of(params: &Params) -> Result<Option<String>, ApiError> {
    let kept = check(&query_object(params), &TRIAL_QUERY)?;
    real_day(&kept, "asOf", AS_OF_SAID)
}

/// A correction: the reason (at least three characters) and, optionally, the day it belongs to.
#[derive(Debug)]
pub(super) struct Reversal {
    /// Why.
    pub reason: String,
    /// The day it belongs to; today when absent.
    pub ledger_date: Option<String>,
}

/// The body of a correction.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(super) fn reversal_body(body: &Value) -> Result<Reversal, ApiError> {
    let kept = check(body, &REVERSAL)?;
    Ok(Reversal {
        reason: kept.text("reason").unwrap_or_default().to_owned(),
        ledger_date: real_day(&kept, "ledgerDate", LEDGER_DATE_SAID)?,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn params(pairs: &[(&str, &str)]) -> Params {
        Params(
            pairs
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect(),
        )
    }

    #[test]
    fn a_day_that_does_not_exist_is_refused_in_words_not_by_the_database() {
        for (pairs, said) in [
            (&[("from", "2026-02-30")][..], FROM_SAID),
            (&[("to", "2026-13-01")], TO_SAID),
        ] {
            assert_eq!(
                journal_filter(&params(pairs)).unwrap_err().to_string(),
                said
            );
        }
        assert_eq!(
            as_of(&params(&[("asOf", "2026-02-30")]))
                .unwrap_err()
                .to_string(),
            AS_OF_SAID
        );
        assert_eq!(
            reversal_body(&json!({"reason": "Wrong year", "ledgerDate": "2026-02-30"}))
                .unwrap_err()
                .to_string(),
            LEDGER_DATE_SAID
        );
    }

    #[test]
    fn the_defaults_are_the_first_page_of_fifty_and_everything_posted() {
        let filter = journal_filter(&params(&[])).unwrap();
        assert_eq!((filter.after_seq, filter.limit), (0, 50));
        assert!(filter.from.is_none() && filter.source_id.is_none());
        assert_eq!(as_of(&params(&[])).unwrap(), None);
    }

    #[test]
    fn a_reason_is_three_characters_after_the_spaces_are_taken_off() {
        for reason in ["", "  ", "no", "  ab  "] {
            assert_eq!(
                reversal_body(&json!({ "reason": reason }))
                    .unwrap_err()
                    .to_string(),
                WHY_SAID,
                "{reason:?}"
            );
        }
        assert_eq!(
            reversal_body(&json!({"reason": "  abc  "})).unwrap().reason,
            "abc"
        );
        assert_eq!(
            reversal_body(&json!({"reason": "日本語"})).unwrap().reason,
            "日本語"
        );
    }
}
