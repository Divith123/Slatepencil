//! Real calendar days.

/// Splits `YYYY-MM-DD` into numbers, without checking the day exists.
fn digits(value: &str) -> Option<(i32, u32, u32)> {
    let b = value.as_bytes();
    let well_formed = b.len() == 10
        && b.iter().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        });
    if !well_formed {
        return None;
    }
    let year = value.get(0..4)?.parse().ok()?;
    let month = value.get(5..7)?.parse().ok()?;
    let day = value.get(8..10)?.parse().ok()?;
    Some((year, month, day))
}

/// Month offsets for Sakamoto's method.
const OFFSET: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];

const fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

const fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        _ => 28,
    }
}

/// Whether text names a real calendar day written `YYYY-MM-DD`: `2026-02-29` and `2026-13-01` are
/// not.
///
/// ```
/// use domain_core::calendar::is_day;
///
/// assert!(is_day("2026-11-06"));
/// assert!(!is_day("2026-13-01"));
/// assert!(!is_day("2026-1-01"));
/// assert!(!is_day(" 2026-11-06"));
/// ```
#[must_use]
pub fn is_day(value: &str) -> bool {
    digits(value).is_some_and(|(year, month, day)| {
        (1..=12).contains(&month) && (1..=days_in_month(year, month)).contains(&day)
    })
}

/// 0 for Sunday to 6 for Saturday, as `Date#getUTCDay` counts; `None` when `day` is not a real day.
///
/// The legacy `weekdayOf` returned `NaN` here, and `1 << NaN` is `1`: an unreal day counted as a
/// Sunday. Callers now get `None` and decide.
///
/// ```
/// use domain_core::calendar::weekday_of;
///
/// assert_eq!(weekday_of("2026-11-06"), Some(5)); // Friday
/// assert_eq!(weekday_of("1970-01-01"), Some(4)); // Thursday
/// assert_eq!(weekday_of("nonsense"), None);
/// ```
#[must_use]
pub fn weekday_of(day: &str) -> Option<u32> {
    if !is_day(day) {
        return None;
    }
    let (year, month, d) = digits(day)?;
    // Sakamoto's method; 0 is Sunday.
    let y = if month < 3 { year - 1 } else { year };
    let index = usize::try_from(month - 1).ok()?;
    let w = (y + y.div_euclid(4) - y.div_euclid(100)
        + y.div_euclid(400)
        + OFFSET.get(index)?
        + i32::try_from(d).ok()?)
    .rem_euclid(7);
    u32::try_from(w).ok()
}

/// Days since 1970-01-01 of a proleptic Gregorian date (Howard Hinnant's `days_from_civil`).
const fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The date of a day count since 1970-01-01 (the inverse of [`days_from_civil`]).
#[allow(clippy::cast_lossless)]
const fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + (month <= 2) as i64, month, day)
}

/// The day `delta` days after `day` (before, when negative), as `YYYY-MM-DD`; `None` when `day` is
/// not a real day or the result leaves years 0000 to 9999.
///
/// ```
/// use domain_core::calendar::add_days;
///
/// assert_eq!(add_days("2026-02-28", 1).as_deref(), Some("2026-03-01"));
/// assert_eq!(add_days("2028-02-28", 1).as_deref(), Some("2028-02-29"));
/// assert_eq!(add_days("2026-01-01", -1).as_deref(), Some("2025-12-31"));
/// assert_eq!(add_days("9999-12-31", 1), None);
/// ```
#[must_use]
pub fn add_days(day: &str, delta: i64) -> Option<String> {
    if !is_day(day) {
        return None;
    }
    let (year, month, d) = digits(day)?;
    let (y, m, dd) = civil_from_days(
        days_from_civil(i64::from(year), i64::from(month), i64::from(d)).checked_add(delta)?,
    );
    (0..=9999)
        .contains(&y)
        .then(|| format!("{y:04}-{m:02}-{dd:02}"))
}

/// Whole days from `from` to `to` (negative when `to` is earlier); `None` unless both are real days.
///
/// ```
/// use domain_core::calendar::days_between;
///
/// assert_eq!(days_between("2026-11-01", "2026-11-30"), Some(29));
/// assert_eq!(days_between("2026-11-30", "2026-11-01"), Some(-29));
/// ```
#[must_use]
pub fn days_between(from: &str, to: &str) -> Option<i64> {
    let (fy, fm, fd) = digits(from).filter(|_| is_day(from))?;
    let (ty, tm, td) = digits(to).filter(|_| is_day(to))?;
    Some(
        days_from_civil(i64::from(ty), i64::from(tm), i64::from(td))
            - days_from_civil(i64::from(fy), i64::from(fm), i64::from(fd)),
    )
}

/// Whether an item that runs from `start` to `end` (inclusive, `YYYY-MM-DD`) falls on `day`.
///
/// ```
/// use domain_core::calendar::covers_day;
///
/// assert!(covers_day("2026-11-01", "2026-11-30", "2026-11-30"));
/// assert!(!covers_day("2026-11-01", "2026-11-30", "2026-12-01"));
/// ```
#[must_use]
pub fn covers_day(start: &str, end: &str, day: &str) -> bool {
    start <= day && day <= end
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weekday_agrees_with_known_dates() {
        assert_eq!(weekday_of("2000-01-01"), Some(6));
        assert_eq!(weekday_of("2024-02-29"), Some(4));
        assert_eq!(weekday_of("0000-01-01"), Some(6));
        assert_eq!(weekday_of("9999-12-31"), Some(5));
    }

    #[test]
    fn leap_years_follow_the_gregorian_rule() {
        assert!(
            is_day("2000-02-29")
                && !is_day("1900-02-29")
                && is_day("2024-02-29")
                && !is_day("2023-02-29")
        );
    }

    #[test]
    fn every_month_has_its_length() {
        for (month, length) in (1..=12).zip([31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]) {
            assert!(is_day(&format!("2026-{month:02}-{length:02}")));
            assert!(!is_day(&format!("2026-{month:02}-{:02}", length + 1)));
        }
    }

    #[test]
    fn adding_days_crosses_months_years_and_leap_days() {
        assert_eq!(add_days("2024-02-28", 2).as_deref(), Some("2024-03-01"));
        assert_eq!(add_days("2023-02-28", 1).as_deref(), Some("2023-03-01"));
        assert_eq!(add_days("2026-12-31", 1).as_deref(), Some("2027-01-01"));
        assert_eq!(add_days("0000-01-01", -1), None);
        assert_eq!(add_days("2026-11-06", 0).as_deref(), Some("2026-11-06"));
        assert_eq!(add_days("2026-11-06", i64::MAX), None);
        assert_eq!(add_days("2026-02-30", 1), None);
        assert_eq!(days_between("2026-02-30", "2026-03-01"), None);
        assert_eq!(days_between("2026-03-01", "2026-3-1"), None);
    }

    #[test]
    fn month_zero_and_day_zero_are_not_days() {
        assert!(!is_day("2026-00-10") && !is_day("2026-10-00"));
    }

    #[test]
    fn a_range_covers_both_its_ends_and_nothing_beyond() {
        assert!(covers_day("2026-11-01", "2026-11-30", "2026-11-01"));
        assert!(covers_day("2026-11-01", "2026-11-30", "2026-11-30"));
        assert!(!covers_day("2026-11-01", "2026-11-30", "2026-10-31"));
        assert!(!covers_day("2026-11-01", "2026-11-30", "2026-12-01"));
    }
}
