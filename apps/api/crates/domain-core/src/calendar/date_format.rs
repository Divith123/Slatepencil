//! How an institution writes a calendar date, chosen during onboarding.

use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// The formats the API accepts; the web app writes every numeric date with the institution's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DateFormat {
    /// `05/03/2014`.
    #[serde(rename = "DD/MM/YYYY")]
    DdMmYyyySlash,
    /// `03/05/2014`.
    #[serde(rename = "MM/DD/YYYY")]
    MmDdYyyySlash,
    /// `2014-03-05`.
    #[serde(rename = "YYYY-MM-DD")]
    YyyyMmDdDash,
    /// `05-03-2014`.
    #[serde(rename = "DD-MM-YYYY")]
    DdMmYyyyDash,
    /// `2014/03/05`.
    #[serde(rename = "YYYY/MM/DD")]
    YyyyMmDdSlash,
    /// `5/3/14`.
    #[serde(rename = "D/M/YY")]
    DMYy,
}

/// The format used when none is saved, or the saved one is unknown.
pub const DEFAULT_DATE_FORMAT: DateFormat = DateFormat::DdMmYyyySlash;

impl DateFormat {
    /// Every format, in the order onboarding lists them.
    pub const ALL: [Self; 6] = [
        Self::DdMmYyyySlash,
        Self::MmDdYyyySlash,
        Self::YyyyMmDdDash,
        Self::DdMmYyyyDash,
        Self::YyyyMmDdSlash,
        Self::DMYy,
    ];

    /// The text stored in the database.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DdMmYyyySlash => "DD/MM/YYYY",
            Self::MmDdYyyySlash => "MM/DD/YYYY",
            Self::YyyyMmDdDash => "YYYY-MM-DD",
            Self::DdMmYyyyDash => "DD-MM-YYYY",
            Self::YyyyMmDdSlash => "YYYY/MM/DD",
            Self::DMYy => "D/M/YY",
        }
    }
}

impl FromStr for DateFormat {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL.into_iter().find(|f| f.as_str() == text).ok_or(())
    }
}

/// The saved choice, or the default for a missing or unknown one.
///
/// ```
/// use domain_core::calendar::{read_date_format, DateFormat, DEFAULT_DATE_FORMAT};
///
/// assert_eq!(read_date_format(Some("YYYY-MM-DD")), DateFormat::YyyyMmDdDash);
/// assert_eq!(read_date_format(Some("nonsense")), DEFAULT_DATE_FORMAT);
/// assert_eq!(read_date_format(None), DEFAULT_DATE_FORMAT);
/// ```
#[must_use]
pub fn read_date_format(value: Option<&str>) -> DateFormat {
    value
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_DATE_FORMAT)
}

/// Which part a date starts with, for date fields that take typed input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum DateOrder {
    /// `05/03/2014`.
    DayFirst,
    /// `03/05/2014`.
    MonthFirst,
    /// `2014-03-05`.
    YearFirst,
}

/// Which part a date written in `format` starts with.
#[must_use]
pub const fn date_order(format: DateFormat) -> DateOrder {
    match format {
        DateFormat::YyyyMmDdDash | DateFormat::YyyyMmDdSlash => DateOrder::YearFirst,
        DateFormat::MmDdYyyySlash => DateOrder::MonthFirst,
        DateFormat::DdMmYyyySlash | DateFormat::DdMmYyyyDash | DateFormat::DMYy => {
            DateOrder::DayFirst
        }
    }
}

/// `2014-03-05` in the given format (`05/03/2014` by default); anything else as an empty string.
/// Only the first ten characters are read, so a timestamp works too.
///
/// ```
/// use domain_core::calendar::{format_date_as, DateFormat};
///
/// assert_eq!(format_date_as(Some("2014-03-05"), DateFormat::DdMmYyyySlash), "05/03/2014");
/// assert_eq!(format_date_as(Some("2014-03-05T10:00:00Z"), DateFormat::DMYy), "5/3/14");
/// assert_eq!(format_date_as(Some("soon"), DateFormat::DMYy), "");
/// assert_eq!(format_date_as(None, DateFormat::DMYy), "");
/// ```
#[must_use]
pub fn format_date_as(iso: Option<&str>, format: DateFormat) -> String {
    let Some(text) = iso else {
        return String::new();
    };
    let b = text.as_bytes();
    let well_formed = b.len() >= 10
        && b.iter().take(10).enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        });
    let (Some(year), Some(month), Some(day)) = (text.get(0..4), text.get(5..7), text.get(8..10))
    else {
        return String::new();
    };
    if !well_formed {
        return String::new();
    }
    match format {
        DateFormat::DdMmYyyySlash => format!("{day}/{month}/{year}"),
        DateFormat::MmDdYyyySlash => format!("{month}/{day}/{year}"),
        DateFormat::YyyyMmDdDash => format!("{year}-{month}-{day}"),
        DateFormat::DdMmYyyyDash => format!("{day}-{month}-{year}"),
        DateFormat::YyyyMmDdSlash => format!("{year}/{month}/{day}"),
        DateFormat::DMYy => {
            let short = |s: &str| s.trim_start_matches('0').to_owned();
            let number = |s: &str| {
                if short(s).is_empty() {
                    "0".to_owned()
                } else {
                    short(s)
                }
            };
            format!(
                "{}/{}/{}",
                number(day),
                number(month),
                year.get(2..).unwrap_or_default()
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_dates_drop_leading_zeros_but_keep_a_lone_zero() {
        assert_eq!(
            format_date_as(Some("2014-00-00"), DateFormat::DMYy),
            "0/0/14"
        );
        assert_eq!(
            format_date_as(Some("2014-03-05"), DateFormat::DMYy),
            "5/3/14"
        );
    }

    #[test]
    fn every_format_has_an_order_and_a_name_that_round_trips() {
        for format in DateFormat::ALL {
            assert_eq!(format.as_str().parse::<DateFormat>(), Ok(format));
            let _ = date_order(format);
        }
        assert_eq!(date_order(DateFormat::MmDdYyyySlash), DateOrder::MonthFirst);
        assert_eq!(date_order(DateFormat::YyyyMmDdSlash), DateOrder::YearFirst);
        assert_eq!(date_order(DateFormat::DMYy), DateOrder::DayFirst);
        assert!("nonsense".parse::<DateFormat>().is_err());
    }
}
