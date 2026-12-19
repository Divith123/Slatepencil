//! Students from spreadsheet rows: the whole file is read, checked, then written in one go.

use std::future::Future;

use domain_operations::bulk::{
    ParsedStudentRow, RowProblem, STUDENTS_MAX_ROWS, StudentGuardian, student_row,
};
use persistence::outbox::{self, NewEvent};
use serde_json::{Value, json};
use sqlx::PgConnection;

use crate::bulk::{
    engine::run::{Importer, Planned},
    student_rows::student_plan::{Placed, Placing, Planner, StudentPlan},
};
use crate::{
    error::AppError,
    extract::access::Access,
    shared::activity::{self, Entry},
};

/// Adds students, and the classes and sections they need when `create_missing` is on.
pub(in crate::bulk) struct Students {
    /// Whether a class or section the file names may be made.
    pub create_missing: bool,
}

impl Importer for Students {
    type Setup = ();
    type Row = ParsedStudentRow;
    type Plan = StudentPlan;
    const KIND: &'static str = "students";
    const NOUN: &'static str = "{person.many}";
    const MAX_ROWS: usize = STUDENTS_MAX_ROWS;
    const RACED: &'static str =
        "{A person} or {group} was added by someone else while this ran. Try the import again.";
    const ERRORS_SHOWN: usize = 200;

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
        student_row(raw, index, year)
    }

    async fn plan(
        &self,
        conn: &mut PgConnection,
        access: &Access,
        (): &(),
        rows: Vec<Self::Row>,
    ) -> Result<Planned<Self::Plan>, AppError> {
        let mut planner = Planner::load(conn, &access.workspace_id, self.create_missing).await?;
        let (mut problems, mut already_there) = (Vec::new(), 0);
        for row in rows {
            let line = row.line;
            match planner.place(row) {
                Placing::Placed(placed) => planner.plan.placed.push(*placed),
                Placing::Already => already_there += 1,
                Placing::Refused(message) => problems.push(RowProblem { line, message }),
            }
        }
        let count = planner.plan.placed.len();
        Ok(Planned {
            valid: count,
            to_create: count,
            to_write: count,
            already_there,
            problems,
            data: planner.plan,
        })
    }

    async fn write(
        &self,
        conn: &mut PgConnection,
        access: &Access,
        plan: &Self::Plan,
    ) -> Result<usize, AppError> {
        insert_classes(conn, &access.workspace_id, plan).await?;
        let added = insert_students(conn, &access.workspace_id, &plan.placed).await?;
        insert_guardians(conn, &plan.placed).await?;
        for p in &plan.placed {
            outbox::enqueue(
                conn,
                &NewEvent {
                    workspace_id: &access.workspace_id,
                    topic: "student.created",
                    aggregate_type: "student",
                    aggregate_id: &p.id,
                    payload: &json!({"sourcedId": p.id}),
                },
            )
            .await?;
            activity::log(
                conn,
                access,
                &Entry {
                    target_type: "student",
                    target_id: &p.id,
                    kind: "student.created",
                    summary: "added the {person} from a spreadsheet".to_owned(),
                    details: json!({}),
                },
            )
            .await?;
        }
        Ok(added)
    }
}

/// The classes and sections the file makes.
async fn insert_classes(
    conn: &mut PgConnection,
    workspace: &str,
    plan: &StudentPlan,
) -> Result<(), sqlx::Error> {
    let positions: Vec<i32> = (plan.next_position..)
        .take(plan.new_classes.len())
        .collect();
    sqlx::query(
        "insert into school_class (id, workspace_id, name, position)
         select * from unnest($1::text[], array_fill($2::text, array[cardinality($1)]), $3::text[], $4::int[])",
    )
    .bind(plan.new_classes.iter().map(|c| c.id.clone()).collect::<Vec<_>>())
    .bind(workspace)
    .bind(plan.new_classes.iter().map(|c| c.name.clone()).collect::<Vec<_>>())
    .bind(positions)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "insert into class_section (id, class_id, name)
         select * from unnest($1::text[], $2::text[], $3::text[])",
    )
    .bind(
        plan.new_sections
            .iter()
            .map(|s| s.id.clone())
            .collect::<Vec<_>>(),
    )
    .bind(
        plan.new_sections
            .iter()
            .map(|s| s.class_id.clone())
            .collect::<Vec<_>>(),
    )
    .bind(
        plan.new_sections
            .iter()
            .map(|s| s.name.clone())
            .collect::<Vec<_>>(),
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// The students; returns how many rows the database inserted.
async fn insert_students(
    conn: &mut PgConnection,
    workspace: &str,
    students: &[Placed],
) -> Result<usize, sqlx::Error> {
    let added = sqlx::query(
        "insert into student (id, workspace_id, first_name, last_name, admission_number, gender,
                              date_of_birth, admission_date, address, class_id, section_id, status)
         select t.id, $2, t.first_name, t.last_name, t.admission_number, t.gender, t.date_of_birth::date,
                t.admission_date::date, t.address, t.class_id, t.section_id, t.status
           from unnest($1::text[], $3::text[], $4::text[], $5::text[], $6::text[], $7::text[], $8::text[],
                       $9::text[], $10::text[], $11::text[], $12::text[])
                as t(id, first_name, last_name, admission_number, gender, date_of_birth, admission_date,
                     address, class_id, section_id, status)",
    )
    .bind(students.iter().map(|p| p.id.clone()).collect::<Vec<_>>())
    .bind(workspace)
    .bind(students.iter().map(|p| p.row.first_name.clone()).collect::<Vec<_>>())
    .bind(students.iter().map(|p| p.row.last_name.clone()).collect::<Vec<_>>())
    .bind(students.iter().map(|p| p.row.admission_number.clone()).collect::<Vec<_>>())
    .bind(students.iter().map(|p| p.row.gender.map(str::to_owned)).collect::<Vec<_>>())
    .bind(students.iter().map(|p| p.row.date_of_birth.clone()).collect::<Vec<_>>())
    .bind(students.iter().map(|p| p.row.admission_date.clone()).collect::<Vec<_>>())
    .bind(students.iter().map(|p| p.row.address.clone()).collect::<Vec<_>>())
    .bind(students.iter().map(|p| p.class_id.clone()).collect::<Vec<_>>())
    .bind(students.iter().map(|p| p.section_id.clone()).collect::<Vec<_>>())
    .bind(students.iter().map(|p| p.row.status.to_owned()).collect::<Vec<_>>())
    .execute(conn)
    .await?;
    Ok(usize::try_from(added.rows_affected()).unwrap_or(usize::MAX))
}

/// The adult each row names, who is the student's primary one.
async fn insert_guardians(conn: &mut PgConnection, students: &[Placed]) -> Result<(), sqlx::Error> {
    let named: Vec<(&Placed, &StudentGuardian)> = students
        .iter()
        .filter_map(|p| p.row.guardian.as_ref().map(|g| (p, g)))
        .collect();
    sqlx::query(
        "insert into guardian (id, student_id, name, relation, phone, email, is_primary)
         select gen_random_uuid()::text, u.*, true
           from unnest($1::text[], $2::text[], $3::text[], $4::text[], $5::text[]) as u",
    )
    .bind(named.iter().map(|(p, _)| p.id.clone()).collect::<Vec<_>>())
    .bind(
        named
            .iter()
            .map(|(_, g)| g.name.clone())
            .collect::<Vec<_>>(),
    )
    .bind(
        named
            .iter()
            .map(|(_, g)| g.relation.to_owned())
            .collect::<Vec<_>>(),
    )
    .bind(
        named
            .iter()
            .map(|(_, g)| g.phone.clone())
            .collect::<Vec<_>>(),
    )
    .bind(
        named
            .iter()
            .map(|(_, g)| g.email.clone())
            .collect::<Vec<_>>(),
    )
    .execute(conn)
    .await?;
    Ok(())
}
