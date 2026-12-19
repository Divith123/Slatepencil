//! A pay period: a year and its month.

use domain_core::calendar::add_days;
use serde::{Deserialize, Serialize};

/// A pay period, checked and kept whole: a year from 2000 to 2100 and its month, 1 through 12.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PayPeriod {
    year: i64,
    month: i64,
}

impl PayPeriod {
    /// The period, or `None` when the year or the month is outside what a pay run may name.
    ///
    /// ```
    /// use domain_finance::payroll::PayPeriod;
    ///
    /// assert!(PayPeriod::new(2026, 1).is_some());
    /// assert!(PayPeriod::new(1999, 1).is_none());
    /// assert!(PayPeriod::new(2026, 13).is_none());
    /// ```
    #[must_use]
    pub fn new(year: i64, month: i64) -> Option<Self> {
        ((2000..=2100).contains(&year) && (1..=12).contains(&month)).then_some(Self { year, month })
    }

    /// The year.
    #[must_use]
    pub const fn year(&self) -> i64 {
        self.year
    }

    /// The month, 1 through 12.
    #[must_use]
    pub const fn month(&self) -> i64 {
        self.month
    }

    /// `YYYY-MM`, how the legacy named a period in its sentences.
    ///
    /// ```
    /// use domain_finance::payroll::PayPeriod;
    ///
    /// assert_eq!(PayPeriod::new(2026, 3).unwrap().label(), "2026-03");
    /// ```
    #[must_use]
    pub fn label(&self) -> String {
        format!("{}-{:02}", self.year, self.month)
    }
}

/// Why a year or a month cannot name a pay run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PeriodError {
    /// The year is not a whole number from 2000 to 2100.
    #[error("Give a real year for the pay run.")]
    Year,
    /// The month is not a whole number from 1 to 12.
    #[error("Give the month of the pay run, 1 through 12.")]
    Month,
}

/// A number the way the legacy `parsePeriod` kept it: cut to a whole number, anything else `NaN`.
fn whole(raw: Option<f64>) -> Option<i64> {
    let value = raw?.trunc();
    #[allow(clippy::cast_possible_truncation)] // a finite value within i64 is checked just above
    (value.is_finite() && value.abs() < 9.0e15).then_some(value as i64)
}

/// Reads a year and a month the way the pay run body names them (`None` is anything that was not
/// a number).
///
/// # Errors
///
/// [`PeriodError::Year`] first, then [`PeriodError::Month`].
///
/// ```
/// use domain_finance::payroll::{PeriodError, parse_period};
///
/// assert_eq!(parse_period(Some(2026.0), Some(1.0)).unwrap().label(), "2026-01");
/// assert_eq!(parse_period(Some(2026.9), Some(12.2)).unwrap().label(), "2026-12");
/// assert_eq!(parse_period(None, Some(1.0)), Err(PeriodError::Year));
/// assert_eq!(parse_period(Some(2026.0), Some(0.0)), Err(PeriodError::Month));
/// ```
pub fn parse_period(year: Option<f64>, month: Option<f64>) -> Result<PayPeriod, PeriodError> {
    let year = whole(year)
        .filter(|y| (2000..=2100).contains(y))
        .ok_or(PeriodError::Year)?;
    let month = whole(month)
        .filter(|m| (1..=12).contains(m))
        .ok_or(PeriodError::Month)?;
    PayPeriod::new(year, month).ok_or(PeriodError::Month)
}

/// The first day and the last day of the month, as `YYYY-MM-DD`.
///
/// ```
/// use domain_finance::payroll::{PayPeriod, month_range};
///
/// let feb = PayPeriod::new(2028, 2).unwrap();
/// assert_eq!(month_range(&feb), ("2028-02-01".to_owned(), "2028-02-29".to_owned()));
/// let dec = PayPeriod::new(2026, 12).unwrap();
/// assert_eq!(month_range(&dec).1, "2026-12-31");
/// ```
#[must_use]
pub fn month_range(period: &PayPeriod) -> (String, String) {
    let from = format!("{}-{:02}-01", period.year, period.month);
    let next = if period.month == 12 {
        format!("{}-01-01", period.year + 1)
    } else {
        format!("{}-{:02}-01", period.year, period.month + 1)
    };
    let to = add_days(&next, -1).unwrap_or_else(|| from.clone());
    (from, to)
}
