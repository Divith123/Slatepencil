//! The days of a week as a mask, for anything that happens on some weekdays and not others: a
//! pickup permission, a menu item, a meal plan. Bit 0 is Sunday and bit 6 is Saturday, as
//! `Date#getUTCDay` counts, and no mask at all (`None`) means every day.

use super::day::weekday_of;

/// Bit 0 is Sunday, bit 6 is Saturday.
pub const ALL_WEEKDAYS: i64 = 0b111_1111;

const DAY_NAMES: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

/// One weekday as a week is read: its bit in a mask and its names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeekDay {
    /// 0 for Sunday to 6 for Saturday.
    pub bit: u32,
    /// `Mon`.
    pub short: &'static str,
    /// `Monday`.
    pub long: &'static str,
}

/// The weekdays in the order a week is read, Monday first.
pub const WEEK: [WeekDay; 7] = [
    WeekDay {
        bit: 1,
        short: "Mon",
        long: "Monday",
    },
    WeekDay {
        bit: 2,
        short: "Tue",
        long: "Tuesday",
    },
    WeekDay {
        bit: 3,
        short: "Wed",
        long: "Wednesday",
    },
    WeekDay {
        bit: 4,
        short: "Thu",
        long: "Thursday",
    },
    WeekDay {
        bit: 5,
        short: "Fri",
        long: "Friday",
    },
    WeekDay {
        bit: 6,
        short: "Sat",
        long: "Saturday",
    },
    WeekDay {
        bit: 0,
        short: "Sun",
        long: "Sunday",
    },
];

const fn has(mask: i64, bit: u32) -> bool {
    mask & (1_i64 << bit) != 0
}

/// Whether a day (`YYYY-MM-DD`) is one the mask names; no mask names every day.
///
/// A text that is not a real day is on no weekday: `false`, where the legacy code quietly counted
/// it as a Sunday.
///
/// ```
/// use domain_core::calendar::on_weekdays;
///
/// assert!(on_weekdays(None, "2026-11-06"));
/// assert!(on_weekdays(Some(1 << 5), "2026-11-06")); // Friday
/// assert!(!on_weekdays(Some(1 << 5), "2026-11-07"));
/// assert!(!on_weekdays(Some(0b111_1111), "not a day"));
/// ```
#[must_use]
pub fn on_weekdays(mask: Option<i64>, day: &str) -> bool {
    match (mask, weekday_of(day)) {
        (None, _) => true,
        (Some(m), Some(weekday)) => has(m, weekday),
        (Some(_), None) => false,
    }
}

/// The days a mask names, as the bit numbers `Date#getUTCDay` counts, Monday first; `None` means
/// every day.
///
/// ```
/// use domain_core::calendar::days_of_mask;
///
/// assert_eq!(days_of_mask(Some(0b0000011)), vec![1, 0]); // Mon, Sun
/// assert_eq!(days_of_mask(None).len(), 7);
/// ```
#[must_use]
pub fn days_of_mask(mask: Option<i64>) -> Vec<u32> {
    WEEK.iter()
        .filter(|day| mask.is_none_or(|m| has(m, day.bit)))
        .map(|day| day.bit)
        .collect()
}

/// A mask from the days chosen; every day, or none, is no limit at all (`None`).
///
/// Days outside 0 to 6 are ignored.
///
/// ```
/// use domain_core::calendar::mask_of_days;
///
/// assert_eq!(mask_of_days(&[1, 2, 3, 4, 5]), Some(0b0111110));
/// assert_eq!(mask_of_days(&[0, 1, 2, 3, 4, 5, 6]), None);
/// assert_eq!(mask_of_days(&[]), None);
/// ```
#[must_use]
pub fn mask_of_days(days: &[u32]) -> Option<i64> {
    let mask = days
        .iter()
        .filter(|&&d| d <= 6)
        .fold(0_i64, |sum, &d| sum | (1_i64 << d));
    (mask != 0 && mask != ALL_WEEKDAYS).then_some(mask)
}

/// `Mon to Fri`, `Sat and Sun`, `Mon, Wed, Fri`: the days a mask names, in words.
///
/// ```
/// use domain_core::calendar::weekdays_label;
///
/// assert_eq!(weekdays_label(Some(0b0111110)), "Mon to Fri");
/// assert_eq!(weekdays_label(Some(0b1000001)), "Sun and Sat");
/// assert_eq!(weekdays_label(Some(0b0101010)), "Mon, Wed, Fri");
/// assert_eq!(weekdays_label(None), "Every day");
/// assert_eq!(weekdays_label(Some(0)), "No day");
/// ```
#[must_use]
pub fn weekdays_label(mask: Option<i64>) -> String {
    let Some(mask) = mask.filter(|&m| m != ALL_WEEKDAYS) else {
        return "Every day".to_owned();
    };
    let days: Vec<(u32, &str)> = (0..7_u32)
        .zip(DAY_NAMES)
        .filter(|&(i, _)| has(mask, i))
        .collect();
    let (Some(&(first, first_name)), Some(&(_, last_name))) = (days.first(), days.last()) else {
        return "No day".to_owned();
    };
    let consecutive = days.len() >= 3
        && (0..days.len()).all(|i| u32::try_from(i).is_ok_and(|i| has(mask, first + i)));
    if consecutive {
        return format!("{first_name} to {last_name}");
    }
    if let [(_, a), (_, b)] = days.as_slice() {
        return format!("{a} and {b}");
    }
    days.iter()
        .map(|&(_, name)| name)
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_that_is_not_a_day_is_on_no_weekday_unless_there_is_no_mask() {
        assert!(!on_weekdays(Some(ALL_WEEKDAYS), "garbage"));
        assert!(on_weekdays(None, "garbage"));
    }
}
