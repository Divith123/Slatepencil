//! The lists an institution can download, what each needs a role to hold, how each is headed, and
//! which field of its own import each column fills when a download is brought back.

use authz::roles::can;
use sqlx::PgConnection;

use domain_institution::exports::Cell;

use super::{context::Context, datasets::money, datasets::people, datasets::simple};
use crate::extract::access::Access;

/// The lists an institution can download, in the order they are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dataset {
    /// The register.
    Students,
    /// The adults on the students' records.
    Guardians,
    /// The staff.
    Staff,
    /// The classes and their sections.
    Classes,
    /// The fees charged.
    FeeStructure,
    /// What each student owes and has paid.
    FeeDues,
    /// The books, as double entry.
    AccountingJournal,
    /// The catalogue.
    Books,
}

/// Every list, in the order the legacy listed them.
pub const ALL: [Dataset; 8] = [
    Dataset::Students,
    Dataset::Guardians,
    Dataset::Staff,
    Dataset::Classes,
    Dataset::FeeStructure,
    Dataset::FeeDues,
    Dataset::AccountingJournal,
    Dataset::Books,
];

/// The ids of the lists, as the address and the log name them.
pub const IDS: [&str; 8] = [
    "students",
    "guardians",
    "staff",
    "classes",
    "fee-structure",
    "fee-dues",
    "accounting-journal",
    "books",
];

impl Dataset {
    /// The id the address and the log name it by.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Students => "students",
            Self::Guardians => "guardians",
            Self::Staff => "staff",
            Self::Classes => "classes",
            Self::FeeStructure => "fee-structure",
            Self::FeeDues => "fee-dues",
            Self::AccountingJournal => "accounting-journal",
            Self::Books => "books",
        }
    }

    /// The list an id names.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        ALL.into_iter().find(|d| d.id() == id)
    }

    /// What a role must hold to download it, besides running the institution.
    #[must_use]
    pub const fn permission(self) -> &'static str {
        match self {
            Self::Students | Self::Guardians => "students.view",
            Self::Staff => "staff.view",
            Self::Classes => "settings.workspace",
            Self::FeeStructure | Self::FeeDues => "fees.view",
            Self::AccountingJournal => "accounting.view",
            Self::Books => "library.view",
        }
    }

    /// Whether the caller's role may download it.
    #[must_use]
    pub fn readable_by(self, access: &Access) -> bool {
        can(&access.role, self.permission())
    }

    /// The field of the list's import that each column fills when a download is brought back, in
    /// column order, or `None` for a column the import does not read: a name repeated for people,
    /// or a figure the ledger works out, such as what is paid.
    #[must_use]
    pub const fn import_keys(self) -> &'static [Option<&'static str>] {
        match self {
            Self::Students => &[
                Some("firstName"),
                Some("lastName"),
                Some("admissionNumber"),
                Some("gender"),
                Some("dateOfBirth"),
                Some("admissionDate"),
                Some("className"),
                Some("sectionName"),
                Some("status"),
                Some("address"),
            ],
            Self::Guardians => &[
                Some("admissionNumber"),
                None,
                None,
                Some("name"),
                Some("relation"),
                Some("phone"),
                Some("email"),
                None,
            ],
            Self::Staff => &[
                Some("employeeId"),
                Some("firstName"),
                Some("lastName"),
                Some("category"),
                Some("designation"),
                Some("department"),
                Some("gender"),
                Some("dateOfBirth"),
                Some("joinedOn"),
                Some("phone"),
                Some("email"),
                Some("address"),
                Some("qualification"),
                Some("status"),
            ],
            Self::Classes => &[
                Some("name"),
                Some("stage"),
                Some("sections"),
                Some("capacity"),
            ],
            Self::FeeStructure => &[
                Some("name"),
                Some("amount"),
                Some("className"),
                Some("dueDate"),
            ],
            Self::FeeDues => &[
                Some("admissionNumber"),
                None,
                None,
                Some("name"),
                Some("amount"),
                None,
                None,
                None,
                Some("dueDate"),
            ],
            Self::AccountingJournal => &[None; 6],
            Self::Books => &[
                Some("title"),
                Some("author"),
                Some("isbn"),
                Some("category"),
                Some("copies"),
                None,
            ],
        }
    }

    /// The headings, in the institution's words.
    #[must_use]
    pub fn columns(self, context: &Context) -> Vec<String> {
        match self {
            Self::Students => people::student_columns(context),
            Self::Guardians => people::guardian_columns(context),
            Self::Staff => people::staff_columns(),
            Self::Classes => simple::class_columns(context),
            Self::FeeStructure => money::fee_structure_columns(context),
            Self::FeeDues => money::fee_dues_columns(context),
            Self::AccountingJournal => {
                domain_finance::accounting::journal_columns(&context.currency)
            }
            Self::Books => simple::book_columns(),
        }
    }

    /// How many rows [`Dataset::rows`] returns, counted the same way so the two can be reconciled.
    ///
    /// # Errors
    ///
    /// The database error.
    pub async fn count(
        self,
        conn: &mut PgConnection,
        context: &Context,
    ) -> Result<i64, sqlx::Error> {
        match self {
            Self::Students => people::count_students(conn, context).await,
            Self::Guardians => people::count_guardians(conn, context).await,
            Self::Staff => people::count_staff(conn, context).await,
            Self::Classes => simple::count_classes(conn, context).await,
            Self::FeeStructure => money::count_fee_structure(conn, context).await,
            Self::FeeDues => money::count_fee_dues(conn, context).await,
            Self::AccountingJournal => money::count_journal(conn, context).await,
            Self::Books => simple::count_books(conn, context).await,
        }
    }

    /// Every row, in an order that only changes when the data does.
    ///
    /// # Errors
    ///
    /// The database error.
    pub async fn rows(
        self,
        conn: &mut PgConnection,
        context: &Context,
    ) -> Result<Vec<Vec<Cell>>, sqlx::Error> {
        match self {
            Self::Students => people::student_rows(conn, context).await,
            Self::Guardians => people::guardian_rows(conn, context).await,
            Self::Staff => people::staff_rows(conn, context).await,
            Self::Classes => simple::class_rows(conn, context).await,
            Self::FeeStructure => money::fee_structure_rows(conn, context).await,
            Self::FeeDues => money::fee_dues_rows(conn, context).await,
            Self::AccountingJournal => money::journal_rows_of(conn, context).await,
            Self::Books => simple::book_rows(conn, context).await,
        }
    }
}
