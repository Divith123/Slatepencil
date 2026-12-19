//! The family portal: the month a parent asks about, and where a guardian stands with the portal.
//!
//! Nothing here touches a database or the clock.

mod invite;
mod months;

pub use invite::{InviteContext, invite_block, portal_status};
pub use months::{month_bounds, parse_month};
