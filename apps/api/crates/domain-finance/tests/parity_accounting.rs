//! A/B parity: the journal, its ordering and its CSV against `legacy/src/accounting/{journal,events,csv}.ts`,
//! which `parity/gen/finance-accounting.ts` ran through the legacy `journalEntries` on 400 seeded ledgers
//! (several time zones, quoted memos, every kind of entry).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_finance::accounting::{Events, csv_of, journal, journal_columns, journal_rows};
use serde_json::{from_value, json};

#[test]
fn journal_rows_and_csv_match() {
    parity_kit::run("accounting_journal", 0.0, |i| {
        let events: Events = from_value(json!({
            "charges": i["charges"],
            "payments": i["payments"],
            "refunds": i["refunds"],
            "runs": i["runs"],
        }))
        .unwrap();
        let period = i["period"]
            .as_object()
            .map(|p| (p["from"].as_str().unwrap(), p["to"].as_str().unwrap()));
        let currency = i["currency"].as_str().unwrap();
        let entries = journal(&events, period);
        let rows = journal_rows(&entries, currency);
        json!({
            "entries": entries,
            "rows": rows,
            "csv": csv_of(&journal_columns(currency), &rows),
        })
    })
    .unwrap();
}
