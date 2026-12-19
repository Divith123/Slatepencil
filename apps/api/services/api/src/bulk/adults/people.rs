//! More adults for students the institution has, and enquiries from before it used Slatepencil.

use domain_operations::bulk::{
    APPLICANTS_MAX_ROWS, ApplicantToAdd, GUARDIANS_MAX_ROWS, GuardianToAdd, HeldAdult,
    ParsedApplicantRow, ParsedGuardianRow, RowProblem, StoredApplicant, applicant_row,
    guardian_row, plan_applicants, plan_guardians,
};
use serde_json::{Value, json};
use sqlx::PgConnection;
use std::future::Future;
use uuid::Uuid;

use crate::bulk::{
    engine::lookups::{class_finder, classes_of, students_by_number},
    engine::run::{Importer, Planned},
};
use crate::{
    error::AppError,
    extract::access::Access,
    shared::activity::{self, Entry},
    shared::workspace_now,
};

fn ids(count: usize) -> Vec<String> {
    (0..count).map(|_| Uuid::new_v4().to_string()).collect()
}

fn rows_written(done: &sqlx::postgres::PgQueryResult) -> usize {
    usize::try_from(done.rows_affected()).unwrap_or(usize::MAX)
}

/// More adults for students the institution has, found by admission number.
pub(in crate::bulk) struct Guardians;

impl Importer for Guardians {
    type Setup = ();
    type Row = ParsedGuardianRow;
    type Plan = Vec<GuardianToAdd>;
    const KIND: &'static str = "guardians";
    const NOUN: &'static str = "guardians";
    const MAX_ROWS: usize = GUARDIANS_MAX_ROWS;
    const RACED: &'static str = "Someone changed these {person.many} while this ran. Try again.";

    fn setup(
        &self,
        _: &mut PgConnection,
        _: &Access,
    ) -> impl Future<Output = Result<(), AppError>> + Send {
        std::future::ready(Ok(()))
    }

    fn parse(&self, (): &(), raw: &Value, index: usize, _: i64) -> Result<Self::Row, RowProblem> {
        guardian_row(raw, index)
    }

    async fn plan(
        &self,
        conn: &mut PgConnection,
        access: &Access,
        (): &(),
        rows: Vec<Self::Row>,
    ) -> Result<Planned<Self::Plan>, AppError> {
        let by_number = students_by_number(conn, &access.workspace_id).await?;
        let mut wanted: Vec<String> = rows
            .iter()
            .filter_map(|r| by_number.get(&r.admission_number.to_lowercase()).cloned())
            .collect();
        wanted.sort();
        wanted.dedup();
        let have: Vec<(String, String, String)> = sqlx::query_as(
            "select g.student_id, g.name, g.phone from guardian g
               join student s on s.id = g.student_id
              where s.workspace_id = $1 and g.student_id = any($2)",
        )
        .bind(&access.workspace_id)
        .bind(&wanted)
        .fetch_all(&mut *conn)
        .await?;
        let held: Vec<HeldAdult> = have
            .into_iter()
            .map(|(student_id, name, phone)| HeldAdult {
                student_id,
                name,
                phone,
            })
            .collect();
        let plan = plan_guardians(&rows, &by_number, &held);
        Ok(Planned {
            valid: plan.to_add.len(),
            to_create: plan.to_add.len(),
            to_write: plan.to_add.len(),
            already_there: plan.already_there,
            problems: plan.problems,
            data: plan.to_add,
        })
    }

    async fn write(
        &self,
        conn: &mut PgConnection,
        _: &Access,
        adults: &Self::Plan,
    ) -> Result<usize, AppError> {
        let done = sqlx::query(
            "insert into guardian (id, student_id, name, relation, phone, email, is_primary)
             select * from unnest($1::text[], $2::text[], $3::text[], $4::text[], $5::text[], $6::text[], $7::bool[])",
        )
        .bind(ids(adults.len()))
        .bind(adults.iter().map(|a| a.student_id.clone()).collect::<Vec<_>>())
        .bind(adults.iter().map(|a| a.name.clone()).collect::<Vec<_>>())
        .bind(adults.iter().map(|a| a.relation.to_owned()).collect::<Vec<_>>())
        .bind(adults.iter().map(|a| a.phone.clone()).collect::<Vec<_>>())
        .bind(adults.iter().map(|a| a.email.clone()).collect::<Vec<_>>())
        .bind(adults.iter().map(|a| a.is_primary).collect::<Vec<_>>())
        .execute(conn)
        .await?;
        Ok(rows_written(&done))
    }
}

/// The papers an institution usually asks for, by the type of institution.
fn default_checklist(kind: &str) -> &'static [&'static str] {
    match kind {
        "school" => &[
            "Birth certificate",
            "Previous school report card",
            "Transfer certificate",
            "Address proof",
            "Passport-size photographs",
        ],
        "college" => &[
            "Previous marksheet",
            "Transfer or migration certificate",
            "Identity proof",
            "Passport-size photographs",
        ],
        "university" => &[
            "Academic transcripts",
            "Identity proof",
            "Passport-size photographs",
            "Statement of purpose",
        ],
        "training" => &["Identity proof", "Passport-size photographs"],
        _ => &["Identity proof"],
    }
}

/// An enquiry that has been written, with the id it was given.
pub(in crate::bulk) struct Written {
    id: String,
}

/// Enquiries from a spreadsheet: the families an institution has been talking to before it uses
/// Slatepencil.
pub(in crate::bulk) struct Applicants;

impl Importer for Applicants {
    type Setup = ();
    type Row = ParsedApplicantRow;
    type Plan = Vec<ApplicantToAdd>;
    const KIND: &'static str = "enquiries";
    const NOUN: &'static str = "enquiries";
    const MAX_ROWS: usize = APPLICANTS_MAX_ROWS;
    const RACED: &'static str = "Someone changed the enquiries while this ran. Try again.";

    fn setup(
        &self,
        _: &mut PgConnection,
        _: &Access,
    ) -> impl Future<Output = Result<(), AppError>> + Send {
        std::future::ready(Ok(()))
    }

    fn parse(
        &self,
        (): &(),
        raw: &Value,
        index: usize,
        year: i64,
    ) -> Result<Self::Row, RowProblem> {
        applicant_row(raw, index, year)
    }

    async fn plan(
        &self,
        conn: &mut PgConnection,
        access: &Access,
        (): &(),
        rows: Vec<Self::Row>,
    ) -> Result<Planned<Self::Plan>, AppError> {
        let classes = classes_of(conn, &access.workspace_id).await?;
        let have: Vec<(String, String, String, String, Option<String>)> = sqlx::query_as(
            "select first_name, last_name, phone, email, date_of_birth::text
               from applicant where workspace_id = $1",
        )
        .bind(&access.workspace_id)
        .fetch_all(&mut *conn)
        .await?;
        let stored: Vec<StoredApplicant> = have
            .into_iter()
            .map(
                |(first_name, last_name, phone, email, date_of_birth)| StoredApplicant {
                    first_name,
                    last_name,
                    phone,
                    email,
                    date_of_birth,
                },
            )
            .collect();
        let plan = plan_applicants(&rows, &class_finder(&classes), &stored);
        Ok(Planned {
            valid: plan.to_add.len(),
            to_create: plan.to_add.len(),
            to_write: plan.to_add.len(),
            already_there: plan.already_there,
            problems: plan.problems,
            data: plan.to_add,
        })
    }

    async fn write(
        &self,
        conn: &mut PgConnection,
        access: &Access,
        people: &Self::Plan,
    ) -> Result<usize, AppError> {
        let ws = &access.workspace_id;
        let kind: String = sqlx::query_scalar("select type from workspace where id = $1")
            .bind(ws)
            .fetch_one(&mut *conn)
            .await?;
        let today = workspace_now::today(conn, ws).await?;
        let written: Vec<Written> = ids(people.len())
            .into_iter()
            .map(|id| Written { id })
            .collect();
        let done = sqlx::query(
            "insert into applicant (id, workspace_id, first_name, last_name, gender, date_of_birth,
                                    guardian_name, guardian_relation, phone, email, address, class_id,
                                    stage, source, enquired_on, applied_on, closed_reason)
             select t.id, $2, t.first_name, t.last_name, t.gender, t.date_of_birth::date,
                    t.guardian_name, t.guardian_relation, t.phone, t.email, t.address, t.class_id,
                    t.stage, t.source, coalesce(t.enquired_on::date, $3::date),
                    case when t.applied then $3::date end, t.reason
               from unnest($1::text[], $4::text[], $5::text[], $6::text[], $7::text[], $8::text[],
                           $9::text[], $10::text[], $11::text[], $12::text[], $13::text[], $14::text[],
                           $15::text[], $16::text[], $17::text[], $18::bool[])
                    as t(id, first_name, last_name, gender, date_of_birth, guardian_name, guardian_relation,
                         phone, email, address, class_id, stage, source, enquired_on, reason, applied)",
        )
        .bind(written.iter().map(|w| w.id.clone()).collect::<Vec<_>>())
        .bind(ws)
        .bind(&today)
        .bind(people.iter().map(|p| p.row.first_name.clone()).collect::<Vec<_>>())
        .bind(people.iter().map(|p| p.row.last_name.clone()).collect::<Vec<_>>())
        .bind(people.iter().map(|p| p.row.gender.map(str::to_owned)).collect::<Vec<_>>())
        .bind(people.iter().map(|p| p.row.date_of_birth.clone()).collect::<Vec<_>>())
        .bind(people.iter().map(|p| p.row.guardian_name.clone()).collect::<Vec<_>>())
        .bind(people.iter().map(|p| p.row.guardian_relation.to_owned()).collect::<Vec<_>>())
        .bind(people.iter().map(|p| p.row.phone.clone()).collect::<Vec<_>>())
        .bind(people.iter().map(|p| p.row.email.clone()).collect::<Vec<_>>())
        .bind(people.iter().map(|p| p.row.address.clone()).collect::<Vec<_>>())
        .bind(people.iter().map(|p| p.class_id.clone()).collect::<Vec<_>>())
        .bind(people.iter().map(|p| p.row.stage.to_owned()).collect::<Vec<_>>())
        .bind(people.iter().map(|p| p.row.source.to_owned()).collect::<Vec<_>>())
        .bind(people.iter().map(|p| p.row.enquired_on.clone()).collect::<Vec<_>>())
        .bind(people.iter().map(|p| p.row.reason.clone()).collect::<Vec<_>>())
        .bind(people.iter().map(|p| p.row.stage == "applied").collect::<Vec<_>>())
        .execute(&mut *conn)
        .await?;
        // The same papers an application collects when it is made by hand.
        let papers = default_checklist(&kind);
        let applied: Vec<String> = written
            .iter()
            .zip(people)
            .filter(|(_, p)| p.row.stage == "applied")
            .map(|(w, _)| w.id.clone())
            .collect();
        sqlx::query(
            "insert into applicant_document (id, applicant_id, name)
             select gen_random_uuid()::text, a, n from unnest($1::text[]) a, unnest($2::text[]) n",
        )
        .bind(&applied)
        .bind(papers.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>())
        .execute(&mut *conn)
        .await?;
        for w in &written {
            activity::log(
                conn,
                access,
                &Entry {
                    target_type: "applicant",
                    target_id: &w.id,
                    kind: "applicant.created",
                    summary: "added the enquiry from a spreadsheet".to_owned(),
                    details: json!({}),
                },
            )
            .await?;
        }
        Ok(rows_written(&done))
    }
}
