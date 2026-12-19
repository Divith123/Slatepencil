//! The finance ledger: immutable, balanced double entry for every amount the school moves.
//!
//! The pure rules are `domain_finance::ledger`, the database half is `persistence::ledger`. This
//! module joins them to the fee desk, scholarships, payroll and the canteen wallet, and serves the
//! chart of accounts, the journal and the trial balance.
//!
//! ## Posting
//!
//! A business write posts its entry in **the same transaction**, as the last step before the commit,
//! under a key derived from the document, so the money and its entry exist together or not at all:
//!
//! | Document | Function | Key |
//! |---|---|---|
//! | Receipt | [`payment_recorded`] | `fee.payment:<id>` |
//! | Void | [`payment_voided`] | `fee.void:<id>` |
//! | Approved refund | [`refund_approved`] | `fee.refund:<id>` |
//! | Charge raised, changed or removed | [`charges_changed`], [`charges_removed`] | `fee.charge:<id>`, then `:2`, `:3` for each change |
//! | Scholarship applied or taken back | [`awards_changed`] | `scholarship.award:<id>`, then `:2`, `:3` |
//! | Pay run posted | [`run_posted`] | `payroll.run:<id>:1` |
//! | Wallet top-up, adjustment | [`wallet_line_written`] | `canteen.topup:<line>`, `canteen.adjust:<line>` |
//! | Order, its refund | [`order_written`] | `canteen.order:<id>`, `canteen.refund:<id>` |
//! | Meal plan, its refund | [`enrolment_written`] | `canteen.plan:<id>`, `canteen.refund:<id>` |
//!
//! Every function takes the transaction's connection and is called as the very last step before the
//! commit: it opens the institution's [`Books`], which takes the institution's ledger lock first
//! (everything it reads afterwards is current, and the lock is the last one the request holds), and
//! then posts. A bulk import posts from `Importer::settle`, after its own record is written. A
//! document that is posted once is not posted again; a document that changes (a charge, an award)
//! posts only the difference between what the books hold and what it says now. [`entry::backfill`] does
//! the same for the rows that existed before the books were kept, and can be run again at any time.
//!
//! A pay run posts its totals only (gross pay, net pay, deductions: three lines), never one
//! person's pay, so whoever may read the books learns nothing about any individual; the `:1` of its
//! key is the group. A run is one group however many people are on it, and no entry the ledger
//! builds has more lines than there are accounts in the chart (twelve), far below the 200 an entry
//! may hold.
//!
//! The permission to read is `accounting.view`, to open an account `accounting.edit`, to correct an
//! entry `accounting.delete`.

mod documents;
mod dto;
pub mod entry;
mod fail;
pub mod input;
mod policy;
mod reading;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use documents::awards::awards_changed;
pub use documents::canteen::{enrolment_written, order_written, wallet_line_written};
pub use documents::charges::{
    Leaving, Scope, awards_of_charge, charges_changed, charges_of_students, charges_removed,
};
pub use documents::fees::{payment_recorded, payment_voided, refund_approved};
pub use documents::payroll::run_posted;
pub use documents::state::Counts;
pub use dto::{
    LedgerAccount, LedgerAccountList, LedgerJournalDetail, LedgerJournalPage, LedgerJournalRow,
    LedgerLineView, LedgerTrialBalance, LedgerTrialRow, LedgerTrialTotal,
};
pub use entry::books::{Books, SYSTEM, seed_accounts};

use crate::state::AppState;

/// The ledger routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(reading::accounts::list, reading::accounts::open))
        .routes(routes!(reading::journal::list))
        .routes(routes!(reading::journal::one))
        .routes(routes!(entry::reverse::handler))
        .routes(routes!(reading::trial::handler))
}
