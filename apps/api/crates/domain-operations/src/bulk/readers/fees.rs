//! Fee lines and the amounts families owe from before the institution used Slatepencil.

use std::collections::{HashMap, HashSet};

use domain_core::{money::parse_minor_units, text::escape_braces};
use serde::Serialize;
use serde_json::Value;

use crate::bulk::{
    shared::cells::{RowProblem, read_source},
    shared::plan::{ClassFind, Planned, class_named, student_numbered},
};
use crate::js::{len, trim};

/// The most fee lines in one file.
pub const FEES_MAX_ROWS: usize = 1000;
/// The most opening dues in one file.
pub const DUES_MAX_ROWS: usize = 2000;
const NAME_MAX: usize = 80;
const OPENING_BALANCE: &str = "Opening balance";
/// The largest amount one line may hold, in minor units.
const MAX_AMOUNT: i64 = 1_000_000_000_000;

fn fail<T>(line: i64, message: impl Into<String>) -> Result<T, RowProblem> {
    Err(RowProblem {
        line,
        message: message.into(),
    })
}

/// An amount cell: above zero, with the decimals the currency has.
fn amount_cell(text: &str, currency: &str) -> Result<i64, String> {
    let minor = parse_minor_units(text, currency);
    if trim(text).is_empty() {
        return Err("The amount is missing.".to_owned());
    }
    match minor {
        Some(m) if m > 0 && m <= MAX_AMOUNT => Ok(m),
        _ => Err(format!(
            "Amount \"{text}\" is not an amount above zero (use digits, like 1500 or 1,500.50)."
        )),
    }
}

/// A row of the fee structure.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedFeeRow {
    /// The row's line.
    pub line: i64,
    /// What the fee is called.
    pub name: String,
    /// Minor units.
    pub amount: i64,
    /// The class the cell names; blank means every student.
    pub class_name: String,
    /// When it is due, `YYYY-MM-DD`.
    pub due_date: String,
}

/// Reads a row of the fee structure: a name, an amount, the class it is for and when it is due.
/// `year` is the current year and `currency` the institution's.
///
/// # Errors
///
/// The row's line and the sentence that says what is wrong.
///
/// ```
/// use domain_operations::bulk::fee_row;
/// use serde_json::json;
///
/// let row = fee_row(&json!({"name": "Tuition", "amount": "1,500.50", "dueDate": "05/04/2026"}), 0, "USD", 2026).unwrap();
/// assert_eq!((row.amount, row.due_date.as_str()), (150_050, "2026-04-05"));
/// ```
pub fn fee_row(
    raw: &Value,
    index: usize,
    currency: &str,
    year: i64,
) -> Result<ParsedFeeRow, RowProblem> {
    let (cells, line) = read_source(raw, index);
    let name = cells.field("name", 200);
    if name.is_empty() {
        return fail(line, "The fee name is missing.");
    }
    if len(&name) > NAME_MAX {
        return fail(line, format!("The fee name is over {NAME_MAX} characters."));
    }
    let amount = amount_cell(&cells.field("amount", 40), currency)
        .map_err(|message| RowProblem { line, message })?;
    let due = cells
        .date("dueDate", "Due date", year)
        .map_err(|message| RowProblem { line, message })?;
    let Some(due_date) = due else {
        return fail(line, "The due date is missing.");
    };
    Ok(ParsedFeeRow {
        line,
        name,
        amount,
        class_name: cells.field("className", 80),
        due_date,
    })
}

/// A fee line to add.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FeeToAdd {
    /// The row's line.
    pub line: i64,
    /// What the fee is called.
    pub name: String,
    /// Minor units.
    pub amount: i64,
    /// `None` is every student.
    pub class_id: Option<String>,
    /// When it is due.
    pub due_date: String,
}

/// Sets the file's fee lines against the institution's classes and the lines it already has. A line
/// it already has (same name, same class) is left as it is; a class it does not have is the row's
/// problem.
#[must_use]
pub fn plan_fees(
    rows: &[ParsedFeeRow],
    find: &dyn Fn(&str) -> ClassFind,
    have: &[(String, Option<String>)],
) -> Planned<FeeToAdd> {
    let key = |name: &str, class_id: Option<&str>| {
        format!("{}|{}", class_id.unwrap_or_default(), name.to_lowercase())
    };
    let stored: HashSet<String> = have.iter().map(|(n, c)| key(n, c.as_deref())).collect();
    let mut seen = HashSet::new();
    let mut plan = Planned::default();
    for row in rows {
        let Some(class_id) = class_named(
            &row.class_name,
            find,
            row.line,
            &mut plan.problems,
            ", or leave the {group} blank for every {person}",
        ) else {
            continue;
        };
        let id = key(&row.name, class_id.as_deref());
        if !seen.insert(id.clone()) {
            plan.problems.push(RowProblem {
                line: row.line,
                message: format!(
                    "{} is listed twice for the same {{group}}.",
                    escape_braces(&row.name)
                ),
            });
            continue;
        }
        if stored.contains(&id) {
            plan.already_there += 1;
        } else {
            plan.to_add.push(FeeToAdd {
                line: row.line,
                name: row.name.clone(),
                amount: row.amount,
                class_id,
                due_date: row.due_date.clone(),
            });
        }
    }
    plan
}

/// A row of opening dues.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedDueRow {
    /// The row's line.
    pub line: i64,
    /// The student's admission number.
    pub admission_number: String,
    /// What to call the charge.
    pub name: String,
    /// Minor units.
    pub amount: i64,
    /// `None` when the row gives no date; the day of the import is used.
    pub due_date: Option<String>,
}

/// Reads a row of opening dues: whose, how much, and what to call it.
///
/// # Errors
///
/// The row's line and the sentence that says what is wrong.
///
/// ```
/// use domain_operations::bulk::due_row;
/// use serde_json::json;
///
/// let row = due_row(&json!({"admissionNumber": "A1", "amount": "50"}), 0, "USD", 2026).unwrap();
/// assert_eq!((row.name.as_str(), row.amount), ("Opening balance", 5000));
/// ```
pub fn due_row(
    raw: &Value,
    index: usize,
    currency: &str,
    year: i64,
) -> Result<ParsedDueRow, RowProblem> {
    let (cells, line) = read_source(raw, index);
    let admission_number = cells.field("admissionNumber", 60);
    if admission_number.is_empty() {
        return fail(line, "The {idNumber} is missing.");
    }
    let named = cells.field("name", 200);
    let name = if named.is_empty() {
        OPENING_BALANCE.to_owned()
    } else {
        named
    };
    if len(&name) > NAME_MAX {
        return fail(line, format!("The name is over {NAME_MAX} characters."));
    }
    let amount = amount_cell(&cells.field("amount", 40), currency)
        .map_err(|message| RowProblem { line, message })?;
    let due_date = cells
        .date("dueDate", "Due date", year)
        .map_err(|message| RowProblem { line, message })?;
    Ok(ParsedDueRow {
        line,
        admission_number,
        name,
        amount,
        due_date,
    })
}

/// A charge to add.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DueToAdd {
    /// The row's line.
    pub line: i64,
    /// The student.
    pub student_id: String,
    /// What the charge is called.
    pub name: String,
    /// Minor units.
    pub amount: i64,
    /// When it is due.
    pub due_date: String,
}

/// Sets the file's dues against the students and the charges they already carry. A student is found
/// by admission number. A charge a student already has with the same name and amount, and the same
/// date when the row gives one, is taken as the same one, so loading the file twice does not double
/// what a family owes.
#[must_use]
pub fn plan_dues(
    rows: &[ParsedDueRow],
    students: &HashMap<String, String>,
    existing: &[(String, String, i64, String)],
    today: &str,
) -> Planned<DueToAdd> {
    let charge_key = |student: &str, name: &str, amount: i64| {
        format!("{student}|{}|{amount}", name.to_lowercase())
    };
    let on_date: HashSet<String> = existing
        .iter()
        .map(|(s, n, a, d)| format!("{}|{d}", charge_key(s, n, *a)))
        .collect();
    let any_date: HashSet<String> = existing
        .iter()
        .map(|(s, n, a, _)| charge_key(s, n, *a))
        .collect();
    let mut named = HashSet::new();
    let mut plan = Planned::default();
    for row in rows {
        let Some(student_id) = student_numbered(
            students,
            &row.admission_number,
            row.line,
            &mut plan.problems,
        ) else {
            continue;
        };
        if !named.insert(format!("{student_id}|{}", row.name.to_lowercase())) {
            plan.problems.push(RowProblem {
                line: row.line,
                message: format!(
                    "{} has \"{}\" listed twice. Give the second one its own name.",
                    row.admission_number, row.name
                ),
            });
            continue;
        }
        let key = charge_key(&student_id, &row.name, row.amount);
        let due_date = row.due_date.clone().unwrap_or_else(|| today.to_owned());
        let held = if row.due_date.is_none() {
            any_date.contains(&key)
        } else {
            on_date.contains(&format!("{key}|{due_date}"))
        };
        if held {
            plan.already_there += 1;
        } else {
            plan.to_add.push(DueToAdd {
                line: row.line,
                student_id,
                name: row.name.clone(),
                amount: row.amount,
                due_date,
            });
        }
    }
    plan
}
