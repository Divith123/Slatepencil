//! Turning a document and its net movement into an entry, and posting it.

use domain_core::text::is_js_space;
use domain_finance::ledger::{
    Journal, JournalDraft, JournalId, LedgerError, MAX_MEMO, MAX_REF, Net, Source,
};
use persistence::ledger::{self, Posted};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::error::AppError;
use crate::ledger::entry::books::Books;

/// The most characters an idempotency key may have.
const MAX_KEY: usize = 64;

/// Makes text safe for a field the database limits to `A-Z a-z 0-9 . _ : -`: anything else becomes
/// a hyphen, and it is cut to 128 characters. Ids the system makes already are, so this only guards
/// an id that came from an older system.
#[must_use]
pub(in crate::ledger) fn token(text: &str) -> String {
    let cleaned: String = text
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | ':' | '-') {
                c
            } else {
                '-'
            }
        })
        .take(128)
        .collect();
    if cleaned.is_empty() {
        crate::ledger::entry::books::SYSTEM.to_owned()
    } else {
        cleaned
    }
}

/// Free text for a memo: one line, no control characters, at most [`MAX_MEMO`] characters.
#[must_use]
pub(in crate::ledger) fn memo(text: &str) -> String {
    let one_line: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let squeezed = one_line
        .split(is_js_space)
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    squeezed.chars().take(MAX_MEMO).collect()
}

/// Whether a document of another system can be the source of an entry under a key derived from its
/// id as it stands: the id uses only the characters the ledger accepts, and `kind:id` with the
/// longest suffix a changing document adds (`:99999`) fits the 64 characters a key may have.
#[must_use]
pub(in crate::ledger) fn is_source_id(kind: &str, id: &str) -> bool {
    const SUFFIX: usize = 6;
    !id.is_empty()
        && id.len() <= MAX_REF
        && token(id) == id
        && kind.len() + 1 + id.len() + SUFFIX <= MAX_KEY
}

/// What an entry records and under which key it is posted.
#[derive(Debug, Clone)]
pub(in crate::ledger) struct Fact<'a> {
    /// The kind of document (`fee.payment`).
    pub kind: &'a str,
    /// Which one.
    pub id: &'a str,
    /// The idempotency key: derived from the document, so posting twice posts once.
    pub key: String,
    /// The day the entry belongs to in the books.
    pub date: &'a str,
    /// What happened, for the person reading the books.
    pub memo: String,
    /// Who allowed it, when somebody had to.
    pub approval: Option<&'a str>,
    /// Who caused it.
    pub actor: Option<&'a str>,
    /// The version of the rules that produced the amounts.
    pub policy: &'static str,
}

/// The entry for a net movement, or `None` when nothing moved.
///
/// # Errors
///
/// The ledger rule a computed entry broke, which is a bug.
pub(in crate::ledger) fn build(
    books: &Books,
    fact: &Fact<'_>,
    net: &Net,
) -> Result<Option<Journal>, LedgerError> {
    if net.is_zero() {
        return Ok(None);
    }
    JournalDraft {
        id: JournalId::parse(&Uuid::new_v4().to_string())?,
        workspace_id: domain_finance::ledger::WorkspaceId::new(books.workspace.clone()).map_err(
            |_| LedgerError::BadCharacter {
                field: "workspace id",
            },
        )?,
        ledger_date: fact.date.to_owned(),
        source: Source {
            kind: fact.kind.to_owned(),
            id: fact.id.to_owned(),
        },
        memo: fact.memo.clone(),
        actor: fact.actor.map_or_else(|| books.actor.clone(), token),
        approval: fact.approval.map(token),
        policy_version: fact.policy.to_owned(),
        idempotency_key: fact.key.clone(),
        reversal_of: None,
        lines: books.chart.lines(net)?,
    }
    .validate()
    .map(Some)
}

/// Builds and posts the entry for a net movement. Returns `None` when nothing moved.
///
/// # Errors
///
/// A bug in the amounts (500), the key being used for other figures (409), or the database error.
pub(in crate::ledger) async fn post_net(
    conn: &mut PgConnection,
    books: &Books,
    fact: &Fact<'_>,
    net: &Net,
) -> Result<Option<Posted>, AppError> {
    match build(books, fact, net)? {
        Some(journal) => Ok(Some(ledger::post(conn, &journal).await?)),
        None => Ok(None),
    }
}

/// Posts the entry of a document that is posted once, under a key derived from the document. A
/// document whose entry exists is not posted again, whoever asks, and whatever the caller's own
/// details are: its first entry stands. Returns the entry the key stands for, or `None` when
/// nothing moved.
///
/// # Errors
///
/// As [`post_net`].
pub(in crate::ledger) async fn post_once(
    conn: &mut PgConnection,
    books: &Books,
    fact: &Fact<'_>,
    net: &Net,
) -> Result<Option<Posted>, AppError> {
    let earlier: Option<(String, i64)> = sqlx::query_as(
        "select id, seq from ledger_journal where workspace_id = $1 and idempotency_key = $2",
    )
    .bind(&books.workspace)
    .bind(&fact.key)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some((journal_id, seq)) = earlier {
        return Ok(Some(Posted {
            journal_id,
            seq,
            replayed: true,
        }));
    }
    post_net(conn, books, fact, net).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_source_id_must_fit_in_the_key_made_from_it() {
        let uuid = "3f2c1a9e-0000-4000-8000-000000000001";
        for kind in [
            "fee.payment",
            "fee.charge",
            "scholarship.award",
            "payroll.run",
            "canteen.refund",
        ] {
            assert!(is_source_id(kind, uuid), "{kind}");
        }
        assert!(!is_source_id("scholarship.award", &"x".repeat(41)));
        assert!(is_source_id("scholarship.award", &"x".repeat(40)));
        assert!(!is_source_id("fee.charge", ""));
        assert!(!is_source_id("fee.charge", "has space"));
        assert!(!is_source_id("fee.charge", "slash/id"));
        assert!(!is_source_id("fee.charge", "ünï"));
    }

    #[test]
    fn text_for_a_ledger_field_is_made_safe_not_refused() {
        assert_eq!(token("member 7/x"), "member-7-x");
        assert_eq!(token(""), super::super::books::SYSTEM);
        assert_eq!(token(&"a".repeat(300)).len(), 128);
        assert_eq!(memo("a\tb\n  c   d"), "a b c d");
        assert_eq!(memo(&"é".repeat(600)).chars().count(), MAX_MEMO);
    }
}
