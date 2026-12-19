//! Moving students into the next academic year: where each group goes, what a plan would do, and
//! what is wrong with it.
//!
//! The legacy rules are `legacy/src/rollover/{plan,rollover.service,rollover.repository}.ts`;
//! `parity/gen/academic-rollover.ts` replays them.

mod plan;
mod preview;
mod resolve;
mod types;

pub use plan::{RawPlan, default_destinations, in_order, read_plan, result_of};
pub use preview::{Drafts, Preview, PreviewUnit, preview};
pub use resolve::{Counts, Resolved, Sitter, State, Totals, resolve, units_of};
pub use types::{
    ClassInfo, Destination, Exception, Outcome, SectionInfo, Unit, place_label, unit_key,
};
