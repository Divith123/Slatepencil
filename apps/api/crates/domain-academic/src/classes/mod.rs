//! Classes (grades) and their sections: the limits, stages, capacity and the way a spreadsheet's
//! class name is matched to a class the institution has.

mod capacity;
mod matching;
mod stages;

pub use capacity::{
    CAPACITY_MAX, CLASS_NAME_MAX, SECTION_NAME_MAX, SECTIONS_PER_CLASS_MAX, read_capacity,
};
pub use matching::{MatchableClass, Matched, match_class, name_for_new_class};
pub use stages::{STAGES, Stage, parse_stage};
