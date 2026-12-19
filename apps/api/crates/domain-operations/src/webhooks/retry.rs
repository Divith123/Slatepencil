//! How patiently a delivery is retried, and when an endpoint is given up on.

/// Attempts at one delivery, the first included.
pub const ATTEMPTS: u32 = 6;
/// Failed attempts in a row, across deliveries, before an endpoint is paused and its owner told.
pub const PAUSE_AFTER_FAILURES: i32 = 10;
/// The hours a replaced signing secret keeps signing beside the new one.
pub const ROTATION_GRACE_HOURS: i64 = 24;
/// The days a delivery and its attempts are kept.
pub const DELIVERY_KEEP_DAYS: i64 = 30;
/// The seconds a receiver has to answer.
pub const TIMEOUT_SECONDS: u64 = 10;

/// Minutes to wait before attempt 2, 3 and so on.
const RETRY_MINUTES: [u32; 5] = [1, 5, 30, 120, 360];

/// Minutes until the next attempt, given how many have been made; `None` once they are used up. The
/// delays only ever grow, so a struggling receiver is given room.
///
/// ```
/// use domain_operations::webhooks::retry::retry_delay_minutes;
///
/// assert_eq!(retry_delay_minutes(1), Some(1));
/// assert_eq!(retry_delay_minutes(5), Some(360));
/// assert_eq!(retry_delay_minutes(6), None);
/// assert_eq!(retry_delay_minutes(0), None);
/// ```
#[must_use]
pub fn retry_delay_minutes(attempts_made: u32) -> Option<u32> {
    if !(1..ATTEMPTS).contains(&attempts_made) {
        return None;
    }
    RETRY_MINUTES
        .get(usize::try_from(attempts_made - 1).ok()?)
        .copied()
}
