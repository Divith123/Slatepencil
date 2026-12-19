//! Notices: the words of a notice kept tidy, whether it is on show, how many people it reaches and
//! where one person stands on it.
//!
//! Nothing here touches a database. The API reads the facts of a notice, asks these rules, and
//! writes what they decide.

mod body;
mod reach;
mod status;

pub use body::clean_body;
pub use reach::{ReachCounts, reach_of};
pub use status::{
    AUDIENCES, BODY_MAX, CLASSES_MAX, NoticeStatus, ReceiptFacts, ReceiptState, TITLE_MAX,
    receipt_state, status_of,
};
