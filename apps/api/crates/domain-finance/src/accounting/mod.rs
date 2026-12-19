//! Accounting: the double-entry journal derived from the fee ledger and posted pay, and the file
//! the books take it in.
//!
//! The legacy rules are `legacy/src/accounting/{journal,events,csv}.ts`;
//! `parity/gen/finance-accounting.ts` replays them.

mod entry;
mod events;
mod export;

pub use entry::{
    Account, EntryKind, JournalEntry, JournalLine, Side, compare_entries, entry_balanced,
    side_total,
};
pub use events::{
    ChargeEvent, Events, PayRunEvent, PaymentEvent, RefundEvent, account_for_method, charge_entry,
    journal, payment_entry, payroll_entry, refund_entry,
};
pub use export::{Cell, csv_of, journal_columns, journal_rows};
