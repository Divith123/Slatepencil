//! Forms, surveys, polls and consent requests: what a form may ask, what is fit to send, what an
//! answer must look like, and where each person stands.
//!
//! One form engine for feedback, polls, custom data collection and consent. A form collects only
//! what it says it is for, each question says why it is asked, a published form is frozen as a
//! numbered version, and answers are kept for a set time and then erased.

mod answers;
mod model;
mod problems;
mod questions;
mod state;
mod summary;

pub use answers::{AnswerProblem, answer_problems, answer_text, clean_answers, js_string};
pub use model::{FormInput, FormKind, Question, QuestionType, limits, utf16_len, whole_if_whole};
pub use problems::{asks_consent, form_problems, publish_problems};
pub use questions::{blank_question, normalize_options, normalize_question, read_questions};
pub use state::{RecipientState, ResponseFact, recipient_state};
pub use summary::{QuestionSummary, summarise};
