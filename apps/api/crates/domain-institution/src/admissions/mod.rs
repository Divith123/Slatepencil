//! Admissions: the road an application takes, the papers asked for, and what a list of applicants
//! is asked to show.
//!
//! Nothing here touches a database. The API reads the facts of an applicant, asks these rules, and
//! writes what they decide.

mod checklist;
mod query;
mod stages;

pub use checklist::{clean_paper_name, default_checklist};
pub use query::{
    ApplicantSearch, Matches, Order, OrderKey, OwnerQueue, SORT_KEYS, SOURCES, applicant_search,
    match_terms, owner_queue, read_sort, sources_in, stages_in,
};
pub use stages::{
    ApplicantFacts, Effects, HOLDING, STAGES, can_move, effects_of, has_seat, is_open, is_stage,
    next_stages, seats_left, why_not,
};
