//! The question bank: what a question must be before it is reviewed, how a blueprint's rules pick
//! questions, how a paper is drawn from a seed and who may approve.
//!
//! ```
//! use domain_academic::questions::normalize_tags;
//!
//! assert_eq!(normalize_tags(&[" Algebra "]), ["algebra"]);
//! ```

mod approval;
mod draw;
mod rules;

pub use approval::{Approval, approval};
pub use draw::{DrawCandidate, Drawn, Shortfall, draw_paper};
pub use rules::{
    BlueprintRule, DIFFICULTIES, Difficulty, OptionFields, QuestionFields, blueprint_problems,
    limits, meets_rule, normalize_tags, question_problems,
};

#[cfg(test)]
mod spec;
