//! Exams: how a percentage becomes a grade, what a person typed into a marks cell, a student's
//! result and the class at a glance.
//!
//! ```
//! use domain_academic::exams::{ScaleId, default_pass_marks, grade_of};
//!
//! assert_eq!(default_pass_marks(50, ScaleId::Letter), 20);
//! assert_eq!(grade_of(55.0, ScaleId::Letter).0, "C");
//! ```

mod grading;
mod marks_input;
mod results;
mod sheet;
pub mod wire;

pub use grading::{
    Band, Scale, ScaleId, all_scales, default_pass_marks, default_pass_percent, default_scale,
    grade_of, scale_of,
};
pub use marks_input::{MarksInput, js_number_text, parse_marks};
pub use results::{
    MarkFact, PaperFacts, StudentResult, Summary, compute_results, summarise, why_not_publish,
};
pub use sheet::{
    ChildExamResult, ChildSubject, ExamBrief, Overall, ResultsSheet, SheetPaper, SheetRow,
    entry_of, overall_of,
};

#[cfg(test)]
mod spec;
