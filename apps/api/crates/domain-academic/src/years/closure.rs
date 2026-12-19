//! The checklist shown before a year is closed.

use serde::Serialize;

/// How much a failed check matters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// The year cannot be closed until it passes.
    Blocker,
    /// Worth a look; closing is allowed.
    Warning,
}

/// One line of the checklist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ClosureItem {
    /// A stable name for the check.
    pub id: &'static str,
    /// What is checked, as a template.
    pub label: &'static str,
    /// What was found.
    pub detail: String,
    /// Whether failing blocks closing.
    pub severity: Severity,
    /// Whether it passed.
    pub ok: bool,
}

/// The checklist and what follows from it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "camelCase")]
pub struct ClosureReport {
    /// The checks, in the order the screen shows them.
    pub items: Vec<ClosureItem>,
    /// Whether every blocking check passed.
    pub can_close: bool,
    /// The year's status.
    pub status: String,
    /// Whether the year was closed and then opened again.
    pub reopened: bool,
}

/// A term, as far as the checklist cares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Period {
    /// `upcoming`, `active` or `completed`.
    pub status: String,
}

/// The year under review.
#[derive(Debug, Clone, Copy)]
pub struct YearFacts<'a> {
    /// `upcoming`, `current`, `completed` or `archived`.
    pub status: &'a str,
    /// Its last day.
    pub end_date: &'a str,
    /// How many days of the week it works.
    pub working_days: usize,
    /// Whether it was reopened after being closed.
    pub reopened: bool,
}

/// Builds the checklist from what the year holds. `today` is the date at the institution.
#[must_use]
pub fn closure_report(
    year: &YearFacts<'_>,
    periods: &[Period],
    events: usize,
    today: &str,
) -> ClosureReport {
    let open = periods.iter().filter(|p| p.status != "completed").count();
    let total = periods.len();
    let ended = today >= year.end_date;
    let items = vec![
        ClosureItem {
            id: "end-date",
            label: "The {academicYear} has reached its end date",
            detail: if ended {
                format!("Ended {}", year.end_date)
            } else {
                format!("Ends {}, which is still ahead", year.end_date)
            },
            severity: Severity::Blocker,
            ok: ended,
        },
        ClosureItem {
            id: "terms",
            label: "All {term.many} are completed",
            detail: if total == 0 {
                "No {term.many} have been created for this year".to_owned()
            } else if open == 0 {
                format!("{total} of {total} completed")
            } else {
                format!("{open} of {total} still running")
            },
            severity: if total == 0 {
                Severity::Warning
            } else {
                Severity::Blocker
            },
            ok: total > 0 && open == 0,
        },
        ClosureItem {
            id: "working-days",
            label: "Working days are set",
            detail: if year.working_days == 0 {
                "No working days chosen yet".to_owned()
            } else {
                format!("{} working days a week", year.working_days)
            },
            severity: Severity::Warning,
            ok: year.working_days > 0,
        },
        ClosureItem {
            id: "calendar",
            label: "Holidays and {exam.many} are on the calendar",
            detail: if events == 0 {
                "No calendar events yet".to_owned()
            } else {
                format!("{events} events added")
            },
            severity: Severity::Warning,
            ok: events > 0,
        },
        ClosureItem {
            id: "another-current",
            label: "A different year is set as current",
            detail: if year.status == "current" {
                "Closing this year leaves no current {academicYear}".to_owned()
            } else {
                "A current year is already in place".to_owned()
            },
            severity: Severity::Warning,
            ok: year.status != "current",
        },
    ];
    ClosureReport {
        can_close: items
            .iter()
            .all(|i| i.severity != Severity::Blocker || i.ok),
        items,
        status: year.status.to_owned(),
        reopened: year.reopened,
    }
}
