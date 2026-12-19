//! A student as the API shows them, and how the register reads them.

use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::error::AppError;
use api_contract::ApiError;

/// The columns a list shows, joined with the class and section names and the adult to call.
pub(super) const SUMMARY: &str = "s.id, s.admission_number, s.first_name, s.last_name, s.gender,
    s.date_of_birth::text as date_of_birth, s.class_id, c.name as class_name, s.section_id,
    sec.name as section_name, s.status,
    (select g.name from guardian g where g.student_id = s.id order by g.is_primary desc, g.created_at asc, g.id limit 1) as guardian_name,
    nullif((select g.phone from guardian g where g.student_id = s.id order by g.is_primary desc, g.created_at asc, g.id limit 1), '') as guardian_phone";

/// The joins `SUMMARY` needs.
pub(super) const JOINS: &str = "from student s
    left join school_class c on c.id = s.class_id
    left join class_section sec on sec.id = s.section_id";

/// What a list needs of a student: the details, where they sit, and who to call.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct StudentSummary {
    /// The student.
    pub id: String,
    /// Their number at the institution.
    pub admission_number: Option<String>,
    /// Given names.
    pub first_name: String,
    /// Family name.
    pub last_name: String,
    /// `male`, `female` or `other`.
    pub gender: Option<String>,
    /// `YYYY-MM-DD`.
    pub date_of_birth: Option<String>,
    /// The class.
    pub class_id: Option<String>,
    /// The class's name.
    pub class_name: Option<String>,
    /// The section.
    pub section_id: Option<String>,
    /// The section's name.
    pub section_name: Option<String>,
    /// `active` or `former`.
    pub status: String,
    /// The first contact's name.
    pub guardian_name: Option<String>,
    /// The first contact's phone, when they have one.
    pub guardian_phone: Option<String>,
}

/// A parent or other adult responsible for a student.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Guardian {
    /// The guardian.
    pub id: String,
    /// Their name.
    pub name: String,
    /// `father`, `mother`, `guardian` or `other`.
    pub relation: String,
    /// Their phone.
    pub phone: String,
    /// Their email.
    pub email: String,
    /// Whether they are the first contact.
    pub is_primary: bool,
}

/// One year of a student's time at the institution.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct YearOfStudy {
    /// The academic year.
    pub year_id: String,
    /// Its name.
    pub year_name: String,
    /// The class they were in.
    pub class_name: String,
    /// The section they were in.
    pub section_name: String,
    /// What became of them: moved up, stayed, left.
    pub outcome: String,
    /// Where they went.
    pub moved_to: String,
}

/// A student with everything the profile shows.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Student {
    /// The summary.
    #[serde(flatten)]
    pub summary: StudentSummary,
    /// When they joined, `YYYY-MM-DD`.
    pub admission_date: Option<String>,
    /// Where they live.
    pub address: String,
    /// The adults responsible for them, in the order they were added.
    pub guardians: Vec<Guardian>,
    /// Earlier years, newest first.
    pub history: Vec<YearOfStudy>,
}

const NOT_FOUND: &str = "That {person} was not found.";

/// One student of this institution, with guardians and history.
pub(super) async fn get(
    conn: &mut PgConnection,
    workspace_id: &str,
    id: &str,
) -> Result<Student, AppError> {
    #[derive(FromRow)]
    struct Row {
        #[sqlx(flatten)]
        summary: StudentSummary,
        admission_date: Option<String>,
        address: String,
    }
    let row: Option<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {SUMMARY}, s.admission_date::text as admission_date, s.address {JOINS} where s.id = $1 and s.workspace_id = $2"
    )))
    .bind(id)
    .bind(workspace_id)
    .fetch_optional(&mut *conn)
    .await?;
    let row = row.ok_or_else(|| ApiError::not_found(NOT_FOUND))?;
    let guardians: Vec<Guardian> = sqlx::query_as(
        "select id, name, relation, phone, email, is_primary from guardian where student_id = $1 order by created_at, id",
    )
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let history: Vec<YearOfStudy> = sqlx::query_as(
        "select sy.academic_year_id as year_id, y.name as year_name, sy.class_name, sy.section_name, sy.outcome, sy.moved_to
           from student_year sy join academic_year y on y.id = sy.academic_year_id
          where sy.student_id = $1 order by y.start_date desc, y.id",
    )
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let mut guardians = guardians;
    // The summary names the first contact the same way a list does.
    let lead = guardians
        .iter()
        .find(|g| g.is_primary)
        .or_else(|| guardians.first());
    let mut summary = row.summary;
    summary.guardian_name = lead.map(|g| g.name.clone());
    summary.guardian_phone = lead.map(|g| g.phone.clone()).filter(|p| !p.is_empty());
    guardians.shrink_to_fit();
    Ok(Student {
        summary,
        admission_date: row.admission_date,
        address: row.address,
        guardians,
        history,
    })
}

/// A student of this institution, or the 404.
pub(super) async fn find(
    conn: &mut PgConnection,
    workspace_id: &str,
    id: &str,
    lock: bool,
) -> Result<(), AppError> {
    let sql = if lock {
        "select id from student where id = $1 and workspace_id = $2 for update"
    } else {
        "select id from student where id = $1 and workspace_id = $2"
    };
    let found: Option<String> = sqlx::query_scalar(sql)
        .bind(id)
        .bind(workspace_id)
        .fetch_optional(conn)
        .await?;
    found
        .map(|_| ())
        .ok_or_else(|| ApiError::not_found(NOT_FOUND).into())
}
