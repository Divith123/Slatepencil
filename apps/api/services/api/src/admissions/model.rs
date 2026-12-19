//! What the admissions routes return, and the reads they share.

use api_contract::ApiError;
use domain_institution::admissions::next_stages;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::error::AppError;

/// The columns of an applicant with what every list needs beside them: the name of the group
/// applied for, the section offered, and the paper counts, read in the same query as the list.
pub(super) const COLUMNS: &str = "applicant.id, applicant.first_name, applicant.last_name, applicant.gender,
    applicant.date_of_birth::text as date_of_birth, applicant.guardian_name, applicant.guardian_relation,
    applicant.phone, applicant.email, applicant.address, applicant.class_id, applicant.offer_section_id,
    applicant.stage, applicant.source, applicant.enquired_on::text as enquired_on,
    applicant.applied_on::text as applied_on, applicant.offered_on::text as offered_on,
    applicant.closed_reason, applicant.student_id, applicant.campaign, applicant.owner_id,
    applicant.owner_name, applicant.contacted_on::text as contacted_on,
    school_class.name as class_name, class_section.name as offer_section_name,
    (select count(*)::int from applicant_document where applicant_document.applicant_id = applicant.id) as paper_total,
    (select count(*)::int from applicant_document where applicant_document.applicant_id = applicant.id and applicant_document.status = 'verified') as paper_verified";

/// The tables `COLUMNS` reads from.
pub(super) const JOINS: &str = "from applicant
    left join school_class on school_class.id = applicant.class_id
    left join class_section on class_section.id = applicant.offer_section_id";

/// How many papers an applicant has and how many are verified.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Papers {
    /// Papers on the checklist.
    pub total: i32,
    /// Papers checked.
    pub verified: i32,
}

/// An applicant as the lists show them.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Applicant {
    /// The applicant.
    pub id: String,
    /// Given names.
    pub first_name: String,
    /// Family name.
    pub last_name: String,
    /// `male`, `female` or `other`.
    pub gender: Option<String>,
    /// `YYYY-MM-DD`.
    pub date_of_birth: Option<String>,
    /// The adult to talk to.
    pub guardian_name: String,
    /// `father`, `mother`, `guardian` or `other`.
    pub guardian_relation: String,
    /// Phone, as digits and a leading plus.
    pub phone: String,
    /// Email, lower-cased.
    pub email: String,
    /// Where they live.
    pub address: String,
    /// The group applied for.
    pub class_id: Option<String>,
    /// The section an offer was made for.
    pub offer_section_id: Option<String>,
    /// Where the application stands.
    pub stage: String,
    /// How the family first came.
    pub source: String,
    /// The day of the enquiry.
    pub enquired_on: String,
    /// The day the application was made.
    pub applied_on: Option<String>,
    /// The day the offer was made.
    pub offered_on: Option<String>,
    /// Why a place was declined or an application withdrawn.
    pub closed_reason: String,
    /// The student this became, once enrolled.
    pub student_id: Option<String>,
    /// Which campaign brought them.
    pub campaign: String,
    /// The member chasing the enquiry.
    pub owner_id: Option<String>,
    /// That member's name.
    pub owner_name: String,
    /// The day the family first heard back.
    pub contacted_on: Option<String>,
    /// The group's name.
    pub class_name: Option<String>,
    /// The offered section's name.
    pub offer_section_name: Option<String>,
    /// Where they could be moved now; the screen offers exactly these.
    pub next_stages: Vec<&'static str>,
    /// The checklist counts.
    pub papers: Papers,
}

/// One paper on an applicant's checklist.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
pub struct Paper {
    /// The paper.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// `required`, `received` or `verified`.
    pub status: String,
}

/// An applicant with their papers.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ApplicantDetail {
    /// The applicant.
    #[serde(flatten)]
    pub applicant: Applicant,
    /// The checklist, oldest first.
    pub documents: Vec<Paper>,
}

/// `{ "applicant": … }`.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ApplicantEnvelope {
    /// The applicant with their papers.
    pub applicant: ApplicantDetail,
}

/// The row an applicant is read from.
#[derive(Debug, FromRow)]
pub(super) struct ApplicantRow {
    pub(super) id: String,
    pub(super) first_name: String,
    pub(super) last_name: String,
    pub(super) gender: Option<String>,
    pub(super) date_of_birth: Option<String>,
    pub(super) guardian_name: String,
    pub(super) guardian_relation: String,
    pub(super) phone: String,
    pub(super) email: String,
    pub(super) address: String,
    pub(super) class_id: Option<String>,
    pub(super) offer_section_id: Option<String>,
    pub(super) stage: String,
    pub(super) source: String,
    pub(super) enquired_on: String,
    pub(super) applied_on: Option<String>,
    pub(super) offered_on: Option<String>,
    pub(super) closed_reason: String,
    pub(super) student_id: Option<String>,
    pub(super) campaign: String,
    pub(super) owner_id: Option<String>,
    pub(super) owner_name: String,
    pub(super) contacted_on: Option<String>,
    pub(super) class_name: Option<String>,
    pub(super) offer_section_name: Option<String>,
    pub(super) paper_total: i32,
    pub(super) paper_verified: i32,
}

impl ApplicantRow {
    /// The applicant as the screens read them.
    pub(super) fn into_applicant(self) -> Applicant {
        Applicant {
            next_stages: next_stages(&self.stage).to_vec(),
            papers: Papers {
                total: self.paper_total,
                verified: self.paper_verified,
            },
            id: self.id,
            first_name: self.first_name,
            last_name: self.last_name,
            gender: self.gender,
            date_of_birth: self.date_of_birth,
            guardian_name: self.guardian_name,
            guardian_relation: self.guardian_relation,
            phone: self.phone,
            email: self.email,
            address: self.address,
            class_id: self.class_id,
            offer_section_id: self.offer_section_id,
            stage: self.stage,
            source: self.source,
            enquired_on: self.enquired_on,
            applied_on: self.applied_on,
            offered_on: self.offered_on,
            closed_reason: self.closed_reason,
            student_id: self.student_id,
            campaign: self.campaign,
            owner_id: self.owner_id,
            owner_name: self.owner_name,
            contacted_on: self.contacted_on,
            class_name: self.class_name,
            offer_section_name: self.offer_section_name,
        }
    }
}

/// "That applicant was not found."
pub(super) fn missing() -> AppError {
    ApiError::not_found("That applicant was not found.").into()
}

/// An applicant of this institution, or a 404.
pub(super) async fn find(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<ApplicantRow, AppError> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} {JOINS} where applicant.id = $1 and applicant.workspace_id = $2"
    )))
    .bind(id)
    .bind(workspace)
    .fetch_optional(conn)
    .await?
    .ok_or_else(missing)
}

/// Holds an applicant of this institution for this transaction, or a 404. Read what a decision
/// rests on after this, in its own statement.
pub(super) async fn lock(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<(), AppError> {
    sqlx::query("select 1 from applicant where id = $1 and workspace_id = $2 for update")
        .bind(id)
        .bind(workspace)
        .fetch_optional(conn)
        .await?
        .ok_or_else(missing)?;
    Ok(())
}

/// The papers of an applicant, oldest first.
async fn papers_of(conn: &mut PgConnection, id: &str) -> Result<Vec<Paper>, sqlx::Error> {
    sqlx::query_as(
        "select id, name, status from applicant_document where applicant_id = $1
          order by created_at asc, name asc",
    )
    .bind(id)
    .fetch_all(conn)
    .await
}

/// One applicant with their papers, or a 404.
pub(super) async fn get(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<ApplicantDetail, AppError> {
    let found = find(conn, workspace, id).await?;
    let documents = papers_of(conn, id).await?;
    let verified = documents.iter().filter(|p| p.status == "verified").count();
    let mut applicant = found.into_applicant();
    applicant.papers = Papers {
        total: i32::try_from(documents.len()).unwrap_or(i32::MAX),
        verified: i32::try_from(verified).unwrap_or(i32::MAX),
    };
    Ok(ApplicantDetail {
        applicant,
        documents,
    })
}

/// How full a section is.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Seat {
    /// The section.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its limit, if it has one.
    pub capacity: Option<i32>,
    /// Students in it.
    pub students: i64,
    /// Offers standing for it besides the applicant asking.
    pub offers: i64,
    /// Places left; none when the section has no limit.
    pub left: Option<i64>,
}

/// How full a section is: its students, and the offers standing for it besides `except`'s own.
pub(super) async fn seats_in(
    conn: &mut PgConnection,
    workspace: &str,
    section: &str,
    name: &str,
    capacity: Option<i32>,
    except: &str,
) -> Result<Seat, sqlx::Error> {
    let students: i64 = sqlx::query_scalar(
        "select count(*) from student where section_id = $1 and workspace_id = $2",
    )
    .bind(section)
    .bind(workspace)
    .fetch_one(&mut *conn)
    .await?;
    let offers: i64 = sqlx::query_scalar(
        "select count(*) from applicant
          where offer_section_id = $1 and stage in ('offered', 'accepted') and id <> $2
            and workspace_id = $3",
    )
    .bind(section)
    .bind(except)
    .bind(workspace)
    .fetch_one(conn)
    .await?;
    Ok(Seat {
        id: section.to_owned(),
        name: name.to_owned(),
        capacity,
        students,
        offers,
        left: domain_institution::admissions::seats_left(capacity.map(i64::from), students, offers),
    })
}
