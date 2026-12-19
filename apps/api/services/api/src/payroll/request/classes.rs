//! The classes of the payroll bodies and queries, field by field, as `payroll.dto.ts` declared them.

use crate::{
    http::{Check, Test},
    payroll::request::validate::{Local, Prop},
};

const fn said(test: Test, message: &'static str) -> Local {
    Local::Check(Check::said(test, message))
}

const fn plain(test: Test) -> Local {
    Local::Check(Check::new(test))
}

macro_rules! person {
    ($message:expr) => {
        Prop::required(&[said(Test::IsString, $message), plain(Test::MaxLength(64))])
    };
}

const AMOUNT_SAID: &str = "Give the amount as a whole number of minor units.";
const NOTE_SAID: &str = "Keep the note within 300 characters.";
const REASON_SAID: &str = "Keep the reason within 300 characters.";
const REAL_YEAR: &str = "Give a real year.";
const LINE_KINDS: [&str; 2] = ["earning", "deduction"];
const DECISIONS: [&str; 2] = ["approved", "rejected"];

const LABEL_60: Prop = Prop::required(&[
    said(Test::IsString, "Give the line a name."),
    said(
        Test::MaxLength(60),
        "Keep the line name within 60 characters.",
    ),
])
.trimmed();
const AMOUNT: Prop = Prop::required(&[
    said(Test::Int, AMOUNT_SAID),
    said(Test::Min(1), AMOUNT_SAID),
]);
const DATE: Prop = Prop::required(&[Local::IsoDate]);
const NOTE: Prop =
    Prop::optional(&[plain(Test::IsString), said(Test::MaxLength(300), NOTE_SAID)]).trimmed();
const REASON: Prop = Prop::optional(&[
    plain(Test::IsString),
    said(Test::MaxLength(300), REASON_SAID),
])
.trimmed();
const TYPE_ID: Prop = person!("Say which kind of leave it is.");

const COMPONENT: [(&str, Prop); 3] = [
    (
        "kind",
        Prop::required(&[said(
            Test::IsIn(&["allowance", "deduction"]),
            "Say whether the line pays in or holds back.",
        )]),
    ),
    ("label", LABEL_60),
    ("amount", AMOUNT),
];

pub(in crate::payroll) const STRUCTURE: [(&str, Prop); 6] = [
    ("staffId", person!("Say who the pay is for.")),
    ("effectiveFrom", DATE),
    (
        "basicAmount",
        Prop::required(&[
            said(
                Test::Int,
                "Give the basic pay as a whole number of minor units.",
            ),
            said(Test::Min(0), "The basic pay cannot be negative."),
        ]),
    ),
    (
        "bankName",
        Prop::optional(&[plain(Test::IsString), plain(Test::MaxLength(80))]).trimmed(),
    ),
    (
        "bankAccount",
        Prop::optional(&[plain(Test::IsString), plain(Test::MaxLength(40))]).trimmed(),
    ),
    (
        "components",
        Prop::optional(&[
            Local::Array(None),
            Local::ArrayMax(30, "A salary holds at most 30 lines."),
        ])
        .of(&COMPONENT),
    ),
];

pub(in crate::payroll) const LEAVE_TYPE: [(&str, Prop); 3] = [
    (
        "name",
        Prop::required(&[
            said(Test::IsString, "Give the leave a name."),
            said(Test::MaxLength(60), "Keep the name within 60 characters."),
        ])
        .trimmed(),
    ),
    (
        "paid",
        Prop::required(&[Local::Bool("Say whether the leave is paid.")]),
    ),
    (
        "daysPerYear",
        Prop::required(&[
            said(Test::Int, "Give the days a year of it is worth."),
            said(Test::Min(0), "The days of a year cannot be negative."),
            said(Test::Max(366), "A year holds at most 366 days."),
        ]),
    ),
];

pub(in crate::payroll) const LEAVE_REQUEST: [(&str, Prop); 5] = [
    ("staffId", person!("Say who the leave is for.")),
    ("typeId", TYPE_ID),
    ("from", DATE),
    ("to", DATE),
    ("reason", REASON),
];

pub(in crate::payroll) const LEAVE_DECISION: [(&str, Prop); 2] = [
    (
        "decision",
        Prop::required(&[said(
            Test::IsIn(&DECISIONS),
            "Decide to approve or reject the leave.",
        )]),
    ),
    ("note", NOTE),
];

const GRANT: [(&str, Prop); 2] = [
    ("typeId", TYPE_ID),
    (
        "days",
        Prop::required(&[
            said(Test::Int, "Give the days as a whole number."),
            said(Test::Min(0), "The days cannot be negative."),
            said(Test::Max(366), "A year holds at most 366 days."),
        ]),
    ),
];

pub(in crate::payroll) const BALANCES: [(&str, Prop); 3] = [
    ("staffId", person!("Say who the leave is for.")),
    (
        "year",
        Prop::required(&[
            said(Test::Int, "Give the year the leave belongs to."),
            said(Test::Min(2000), REAL_YEAR),
            said(Test::Max(2100), REAL_YEAR),
        ]),
    ),
    (
        "grants",
        Prop::required(&[
            Local::Array(Some("There are no grants to save.")),
            Local::ArrayMax(30, "A year holds at most 30 kinds of leave."),
        ])
        .of(&GRANT),
    ),
];

const MARK: [(&str, Prop); 3] = [
    ("staffId", person!("Say who the day is for.")),
    (
        "state",
        Prop::required(&[said(
            Test::IsIn(&["present", "absent"]),
            "Mark the day present or absent.",
        )]),
    ),
    (
        "note",
        Prop::optional(&[plain(Test::IsString), plain(Test::MaxLength(200))]).trimmed(),
    ),
];

pub(in crate::payroll) const TIME: [(&str, Prop); 2] = [
    ("date", DATE),
    (
        "marks",
        Prop::required(&[
            Local::Array(Some("There are no marks to save.")),
            Local::ArrayMax(500, "A day holds at most 500 marks."),
        ])
        .of(&MARK),
    ),
];

const WEEKDAY_SAID: &str = "The weekday runs 0 (Sunday) through 6 (Saturday).";
const SHIFT_DAY: [(&str, Prop); 3] = [
    (
        "weekday",
        Prop::required(&[
            said(Test::Int, "Say which day of the week it is."),
            said(Test::Min(0), WEEKDAY_SAID),
            said(Test::Max(6), WEEKDAY_SAID),
        ]),
    ),
    ("start", Prop::required(&[Local::Clock])),
    ("end", Prop::required(&[Local::Clock])),
];

pub(in crate::payroll) const SHIFTS: [(&str, Prop); 2] = [
    ("staffId", person!("Say who the week is for.")),
    (
        "days",
        Prop::required(&[
            Local::Array(Some("There are no days to save.")),
            Local::ArrayMax(7, "A week holds seven days."),
        ])
        .of(&SHIFT_DAY),
    ),
];

const RUN_YEAR_SAID: &str = "Give a real year for the pay run.";
const RUN_MONTH_SAID: &str = "Give the month of the pay run, 1 through 12.";
pub(in crate::payroll) const RUN: [(&str, Prop); 2] = [
    (
        "year",
        Prop::required(&[
            said(Test::Int, RUN_YEAR_SAID),
            said(Test::Min(2000), RUN_YEAR_SAID),
            said(Test::Max(2100), RUN_YEAR_SAID),
        ]),
    ),
    (
        "month",
        Prop::required(&[
            said(Test::Int, RUN_MONTH_SAID),
            said(Test::Min(1), RUN_MONTH_SAID),
            said(Test::Max(12), RUN_MONTH_SAID),
        ]),
    ),
];

pub(in crate::payroll) const LINE: [(&str, Prop); 4] = [
    ("slipId", person!("Say which payslip the line belongs to.")),
    (
        "kind",
        Prop::required(&[said(
            Test::IsIn(&LINE_KINDS),
            "Say whether the line pays in or holds back.",
        )]),
    ),
    ("label", LABEL_60),
    ("amount", AMOUNT),
];

pub(in crate::payroll) const CLAIM: [(&str, Prop); 4] = [
    (
        "staffId",
        Prop::optional(&[plain(Test::IsString), plain(Test::MaxLength(64))]),
    ),
    ("date", DATE),
    (
        "label",
        Prop::required(&[
            said(Test::IsString, "Give the claim a name."),
            said(Test::MaxLength(120), "Keep the name within 120 characters."),
        ])
        .trimmed(),
    ),
    ("amount", AMOUNT),
];

pub(in crate::payroll) const CLAIM_DECISION: [(&str, Prop); 2] = [
    (
        "decision",
        Prop::required(&[said(
            Test::IsIn(&DECISIONS),
            "Decide to approve or reject the claim.",
        )]),
    ),
    ("note", NOTE),
];

pub(in crate::payroll) const MY_LEAVE: [(&str, Prop); 4] = [
    ("typeId", TYPE_ID),
    ("from", DATE),
    ("to", DATE),
    ("reason", REASON),
];

const YEAR_FILTER: Prop = Prop::optional(&[
    said(Test::Int, REAL_YEAR),
    said(Test::Min(2000), REAL_YEAR),
    said(Test::Max(2100), REAL_YEAR),
])
.numeric();
const STAFF_FILTER: Prop = Prop::optional(&[plain(Test::IsString), plain(Test::MaxLength(64))]);

pub(in crate::payroll) const LIST_QUERY: [(&str, Prop); 5] = [
    (
        "status",
        Prop::optional(&[said(
            Test::IsIn(&["pending", "approved", "rejected", "paid", "all"]),
            "Pick a status to filter by.",
        )]),
    ),
    ("year", YEAR_FILTER),
    ("staffId", STAFF_FILTER),
    (
        "limit",
        Prop::optional(&[
            said(Test::Int, "The page size is a whole number."),
            plain(Test::Min(1)),
            plain(Test::Max(200)),
        ])
        .numeric(),
    ),
    (
        "offset",
        Prop::optional(&[
            said(Test::Int, "The page offset is a whole number."),
            plain(Test::Min(0)),
        ])
        .numeric(),
    ),
];

pub(in crate::payroll) const DATE_QUERY: [(&str, Prop); 3] = [
    ("date", Prop::optional(&[Local::IsoDate])),
    ("year", YEAR_FILTER),
    ("staffId", STAFF_FILTER),
];
