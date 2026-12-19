//! The rules a refund has to keep: a receipt can give back only what it still holds, and nobody
//! signs off their own request.

use domain_core::calendar::{add_days, is_day, weekday_of};
use serde::{Deserialize, Serialize};

/// What of a receipt can still go back: what it took, less the refunds already approved.
///
/// ```
/// use domain_finance::fees::refundable_amount;
///
/// assert_eq!(refundable_amount(1000, 300), 700);
/// assert_eq!(refundable_amount(1000, 1200), 0);
/// ```
#[must_use]
pub fn refundable_amount(received: i64, approved_refunds: i64) -> i64 {
    received.saturating_sub(approved_refunds).max(0)
}

/// Whether `decider_id` may approve or decline the refund `raised_by_id` asked for. A refund with
/// no named maker, which happens when the member has since left, has nobody to bar.
///
/// ```
/// use domain_finance::fees::may_decide_refund;
///
/// assert!(!may_decide_refund(Some("m1"), "m1"));
/// assert!(may_decide_refund(Some("m1"), "m2"));
/// assert!(may_decide_refund(None, "m1"));
/// ```
#[must_use]
pub fn may_decide_refund(raised_by_id: Option<&str>, decider_id: &str) -> bool {
    raised_by_id != Some(decider_id)
}

/// A Monday-to-Sunday week as the two dates it runs between.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeekBounds {
    /// The Monday, `YYYY-MM-DD`.
    pub from: String,
    /// The Sunday, `YYYY-MM-DD`.
    pub to: String,
}

/// The week an ISO date falls in, Monday to Sunday. The institution's "today" is a date in its own
/// time zone, so the arithmetic stays on the calendar, not on a clock.
///
/// `None` when `iso_date` is not a real day.
///
/// # Differs from the legacy
///
/// The legacy used `Date.UTC(year, ...)`, which reads years 0 to 99 as 1900 to 1999, so
/// `weekBounds("0050-01-01")` answered with a week in 1950. Here year 50 is year 50. It also
/// printed years below 1000 without zero padding (`203-06-06`, not a valid ISO date); here they
/// are padded to four digits.
///
/// ```
/// use domain_finance::fees::week_bounds;
///
/// let week = week_bounds("2026-11-06").unwrap(); // a Friday
/// assert_eq!((week.from.as_str(), week.to.as_str()), ("2026-11-02", "2026-11-08"));
/// assert!(week_bounds("2026-02-30").is_none());
/// ```
#[must_use]
pub fn week_bounds(iso_date: &str) -> Option<WeekBounds> {
    if !is_day(iso_date) {
        return None;
    }
    let since_monday = i64::from((weekday_of(iso_date)? + 6) % 7);
    let monday = add_days(iso_date, -since_monday)?;
    let sunday = add_days(&monday, 6)?;
    Some(WeekBounds {
        from: monday,
        to: sunday,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refunds_never_go_negative() {
        assert_eq!(refundable_amount(0, 0), 0);
        assert_eq!(refundable_amount(i64::MIN, i64::MAX), 0);
    }

    #[test]
    fn a_week_starting_on_monday_is_its_own_first_day() {
        let w = week_bounds("2026-11-02").unwrap();
        assert_eq!(
            (w.from.as_str(), w.to.as_str()),
            ("2026-11-02", "2026-11-08")
        );
    }

    #[test]
    fn a_sunday_belongs_to_the_week_before_it() {
        let w = week_bounds("2026-11-08").unwrap();
        assert_eq!(w.from, "2026-11-02");
    }

    #[test]
    fn weeks_cross_year_ends_and_the_edge_of_the_calendar() {
        assert_eq!(week_bounds("2026-01-01").unwrap().from, "2025-12-29");
        assert_eq!(week_bounds("0000-01-01"), None); // its Monday is in year -1
        assert_eq!(week_bounds("9999-12-31"), None); // its Sunday is in year 10000
    }

    #[test]
    fn text_that_is_not_a_day_has_no_week() {
        assert_eq!(week_bounds("soon"), None);
        assert_eq!(week_bounds("2026-02-30"), None);
        assert!(!may_decide_refund(Some("m"), "m") && may_decide_refund(None, "m"));
    }
}
