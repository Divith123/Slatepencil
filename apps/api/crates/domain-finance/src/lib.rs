//! Money rules: how a payment settles charges, where a charge stands, what a refund may take, how
//! scholarships and payroll are worked out, the accounting journal, and the immutable double-entry
//! ledger.
//!
//! Every rule is a plain function over minor units and `YYYY-MM-DD` text: no database, no clock.
//! The legacy behaviour is `legacy/src/fees/*.ts` and its siblings; `parity/gen/finance-*.ts`
//! replay it. The ledger has no legacy counterpart and is held to proptest laws instead.

#![forbid(unsafe_code)]

pub mod accounting;
pub mod fees;
pub mod ledger;
pub mod payroll;
pub mod scholarships;
