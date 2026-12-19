//! Outbound webhooks.

mod attempt;
mod fanout;
mod retention;
mod sender;

pub use attempt::{Outcome, PAUSED_TOPIC, purge, run_due};
pub use fanout::fan_out;
pub use retention::{purge_batch, purgeable};
pub use sender::{PostResult, SendError, Sender};
