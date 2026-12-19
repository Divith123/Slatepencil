//! What the library returns, and the reads every library route shares.

use api_contract::ApiError;
use domain_campus::library::{LibraryRules, default_rules, loan_status};
use domain_core::names::full_name;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::{error::AppError, shared::workspace_now};

/// A title on the shelf.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Book {
    /// The book.
    pub id: String,
    /// What it is called.
    pub title: String,
    /// Who wrote it, or empty.
    pub author: String,
    /// Its ISBN, or empty.
    pub isbn: String,
    /// `textbook`, `reference`, `fiction`, `non-fiction` or `competition`.
    pub category: String,
    /// Copies the library owns.
    pub copies_total: i32,
    /// Copies on the shelf now.
    pub copies_available: i32,
    /// Where it sits in the catalogue.
    pub position: i32,
}

/// A copy with a person.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Loan {
    /// The loan.
    pub id: String,
    /// The book.
    pub book_id: String,
    /// Its title.
    pub book_title: String,
    /// `student` or `staff`.
    pub borrower_kind: &'static str,
    /// The student's or staff member's id.
    pub borrower_id: String,
    /// The student, for screens that only know students.
    pub student_id: Option<String>,
    /// The member of staff.
    pub staff_id: Option<String>,
    /// The borrower's name, student or staff (the field is named for the screens that only knew
    /// students).
    pub student_name: String,
    /// Admission number of a student, employee ID of a member of staff.
    pub admission_number: String,
    /// Class of a student, designation of a member of staff.
    pub class_name: String,
    /// The day it went out.
    pub issued_on: String,
    /// The day it is due back.
    pub due_on: String,
    /// The day it came back, if it has.
    pub returned_on: Option<String>,
    /// Times it was extended.
    pub renewals: i32,
    /// The fine it earned on its return (minor units).
    pub fine_amount: i64,
    /// `issued` while out on time, `overdue` past its due day, `returned` once back.
    pub status: &'static str,
}

/// How the library lends, and whether the librarian has changed it from the defaults.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Rules {
    /// Days a book may stay out.
    pub loan_days: i32,
    /// The fine for each late day (minor units).
    pub fine_per_day: i64,
    /// Books one person may hold at once.
    pub max_loans: i32,
    /// Times a loan may be extended.
    pub max_renewals: i32,
    /// False while the institution still lends by the defaults of its type.
    pub custom: bool,
}

pub(super) const BOOK_COLUMNS: &str =
    "b.id, b.title, b.author, b.isbn, b.category, b.copies_total, b.copies_available, b.position";

/// The loan joined to its book and its borrower; `where` and `order by` are appended.
pub(super) const LOAN_SELECT: &str = "select l.id, l.book_id, b.title as book_title, l.student_id, l.staff_id,
        s.first_name as student_first, s.last_name as student_last, s.admission_number, c.name as class_name,
        m.first_name as staff_first, m.last_name as staff_last, m.employee_id, m.designation,
        l.issued_on::text as issued_on, l.due_on::text as due_on, l.returned_on::text as returned_on,
        l.renewals, l.fine_amount
   from library_loan l
   join library_book b on b.id = l.book_id
   left join student s on s.id = l.student_id
   left join staff_member m on m.id = l.staff_id
   left join school_class c on c.id = s.class_id";

#[derive(FromRow)]
pub(super) struct LoanRow {
    id: String,
    book_id: String,
    book_title: String,
    student_id: Option<String>,
    staff_id: Option<String>,
    student_first: Option<String>,
    student_last: Option<String>,
    admission_number: Option<String>,
    class_name: Option<String>,
    staff_first: Option<String>,
    staff_last: Option<String>,
    employee_id: Option<String>,
    designation: Option<String>,
    issued_on: String,
    due_on: String,
    returned_on: Option<String>,
    renewals: i32,
    fine_amount: i64,
}

impl LoanRow {
    /// The loan as the screens read it on `today`.
    pub(super) fn into_loan(self, today: &str) -> Loan {
        let status = loan_status(self.returned_on.as_deref(), &self.due_on, today);
        let (name, number, group) = match (&self.student_first, &self.staff_first) {
            (Some(first), _) => (
                full_name(first, self.student_last.as_deref()),
                self.admission_number.unwrap_or_default(),
                self.class_name.unwrap_or_default(),
            ),
            (None, Some(first)) => (
                full_name(first, self.staff_last.as_deref()),
                self.employee_id.unwrap_or_default(),
                self.designation.unwrap_or_default(),
            ),
            (None, None) => (String::new(), String::new(), String::new()),
        };
        Loan {
            borrower_kind: if self.staff_first.is_some() {
                "staff"
            } else {
                "student"
            },
            borrower_id: self
                .student_id
                .clone()
                .or_else(|| self.staff_id.clone())
                .unwrap_or_default(),
            id: self.id,
            book_id: self.book_id,
            book_title: self.book_title,
            student_id: self.student_id,
            staff_id: self.staff_id,
            student_name: name,
            admission_number: number,
            class_name: group,
            issued_on: self.issued_on,
            due_on: self.due_on,
            returned_on: self.returned_on,
            renewals: self.renewals,
            fine_amount: self.fine_amount,
            status,
        }
    }
}

pub(super) fn book_missing() -> AppError {
    ApiError::not_found("That book is not on the shelf.").into()
}

pub(super) fn loan_missing() -> AppError {
    ApiError::not_found("That loan is not on the books.").into()
}

/// A book of this institution.
pub(super) async fn book(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<Book, AppError> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {BOOK_COLUMNS} from library_book b where b.workspace_id = $1 and b.id = $2"
    )))
    .bind(workspace)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(book_missing)
}

/// A loan of this institution, as the screens read it on `today`.
pub(super) async fn loan(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
    today: &str,
) -> Result<Loan, AppError> {
    let row: Option<LoanRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{LOAN_SELECT} where l.workspace_id = $1 and l.id = $2"
    )))
    .bind(workspace)
    .bind(id)
    .fetch_optional(conn)
    .await?;
    Ok(row.ok_or_else(loan_missing)?.into_loan(today))
}

#[derive(FromRow)]
struct DeskRow {
    kind_of_institution: String,
    institution_kind: String,
    currency: String,
    loan_days: Option<i32>,
    fine_per_day: Option<i64>,
    max_loans: Option<i32>,
    max_renewals: Option<i32>,
}

/// How this institution lends, whether those are its own rules, and what day it is there.
pub(super) async fn desk(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<(LibraryRules, bool, String), AppError> {
    let row: DeskRow = sqlx::query_as(
        "select w.type as kind_of_institution, w.institution_kind, w.currency,
                r.loan_days, r.fine_per_day, r.max_loans, r.max_renewals
           from workspace w left join library_rule r on r.workspace_id = w.id
          where w.id = $1",
    )
    .bind(workspace)
    .fetch_one(&mut *conn)
    .await?;
    let saved = match (
        row.loan_days,
        row.fine_per_day,
        row.max_loans,
        row.max_renewals,
    ) {
        (Some(loan_days), Some(fine_per_day), Some(max_loans), Some(max_renewals)) => {
            Some(LibraryRules {
                loan_days,
                fine_per_day,
                max_loans,
                max_renewals,
            })
        }
        _ => None,
    };
    let custom = saved.is_some();
    let rules = saved.unwrap_or_else(|| {
        default_rules(
            &row.kind_of_institution,
            &row.institution_kind,
            &row.currency,
        )
    });
    let today = workspace_now::today(conn, workspace).await?;
    Ok((rules, custom, today))
}
