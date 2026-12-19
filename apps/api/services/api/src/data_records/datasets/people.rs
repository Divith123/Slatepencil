//! The lists of people: students, the adults on their records, and staff.

use sqlx::{FromRow, PgConnection};

use domain_institution::exports::Cell;

use crate::data_records::context::Context;

pub(in crate::data_records) fn student_columns(c: &Context) -> Vec<String> {
    vec![
        "First name".to_owned(),
        "Last name".to_owned(),
        c.heading("{IdNumber}"),
        "Gender".to_owned(),
        "Date of birth".to_owned(),
        c.heading("{JoinDate}"),
        c.heading("{Group}"),
        c.heading("{Section}"),
        "Status".to_owned(),
        "Address".to_owned(),
    ]
}

pub(in crate::data_records) fn guardian_columns(c: &Context) -> Vec<String> {
    vec![
        c.heading("{IdNumber}"),
        "First name".to_owned(),
        "Last name".to_owned(),
        c.heading("{Guardian} name"),
        "Relation".to_owned(),
        "Phone".to_owned(),
        "Email".to_owned(),
        "Primary contact".to_owned(),
    ]
}

pub(in crate::data_records) fn staff_columns() -> Vec<String> {
    [
        "Employee ID",
        "First name",
        "Last name",
        "Category",
        "Designation",
        "Department",
        "Gender",
        "Date of birth",
        "Joined on",
        "Phone",
        "Email",
        "Address",
        "Qualification",
        "Status",
    ]
    .map(str::to_owned)
    .to_vec()
}

pub(in crate::data_records) async fn count_students(
    conn: &mut PgConnection,
    c: &Context,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("select count(*) from student where workspace_id = $1")
        .bind(&c.workspace_id)
        .fetch_one(conn)
        .await
}

pub(in crate::data_records) async fn count_guardians(
    conn: &mut PgConnection,
    c: &Context,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "select count(*) from guardian g join student s on s.id = g.student_id where s.workspace_id = $1",
    )
    .bind(&c.workspace_id)
    .fetch_one(conn)
    .await
}

pub(in crate::data_records) async fn count_staff(
    conn: &mut PgConnection,
    c: &Context,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("select count(*) from staff_member where workspace_id = $1")
        .bind(&c.workspace_id)
        .fetch_one(conn)
        .await
}

type Text = Option<String>;

#[derive(FromRow)]
struct StudentRow {
    first_name: String,
    last_name: String,
    admission_number: Text,
    gender: Text,
    date_of_birth: Text,
    admission_date: Text,
    class_name: Text,
    section_name: Text,
    status: String,
    address: String,
}

pub(in crate::data_records) async fn student_rows(
    conn: &mut PgConnection,
    c: &Context,
) -> Result<Vec<Vec<Cell>>, sqlx::Error> {
    let rows: Vec<StudentRow> = sqlx::query_as(
        "select s.first_name, s.last_name, s.admission_number, s.gender, s.date_of_birth::text as date_of_birth,
                s.admission_date::text as admission_date, c.name as class_name, sec.name as section_name,
                s.status, s.address
           from student s
           left join school_class c on c.id = s.class_id
           left join class_section sec on sec.id = s.section_id
          where s.workspace_id = $1
          order by lower(s.first_name) asc, lower(s.last_name) asc, s.id asc",
    )
    .bind(&c.workspace_id)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| {
            vec![
                Cell::Text(r.first_name),
                Cell::Text(r.last_name),
                r.admission_number.into(),
                r.gender.into(),
                r.date_of_birth.into(),
                r.admission_date.into(),
                r.class_name.into(),
                r.section_name.into(),
                Cell::Text(r.status),
                Cell::Text(r.address),
            ]
        })
        .collect())
}

#[derive(FromRow)]
struct GuardianRow {
    admission_number: Text,
    first_name: String,
    last_name: String,
    name: String,
    relation: String,
    phone: String,
    email: String,
    is_primary: bool,
}

/// A yes or no, written the way a person would fill it into a spreadsheet.
fn yes_no(value: bool) -> Cell {
    Cell::Text(if value { "Yes" } else { "No" }.to_owned())
}

pub(in crate::data_records) async fn guardian_rows(
    conn: &mut PgConnection,
    c: &Context,
) -> Result<Vec<Vec<Cell>>, sqlx::Error> {
    let rows: Vec<GuardianRow> = sqlx::query_as(
        "select s.admission_number, s.first_name, s.last_name, g.name, g.relation, g.phone, g.email, g.is_primary
           from guardian g join student s on s.id = g.student_id
          where s.workspace_id = $1
          order by lower(s.first_name) asc, lower(s.last_name) asc, s.id asc,
                   g.is_primary desc, lower(g.name) asc, g.id asc",
    )
    .bind(&c.workspace_id)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| {
            vec![
                r.admission_number.into(),
                Cell::Text(r.first_name),
                Cell::Text(r.last_name),
                Cell::Text(r.name),
                Cell::Text(r.relation),
                Cell::Text(r.phone),
                Cell::Text(r.email),
                yes_no(r.is_primary),
            ]
        })
        .collect())
}

#[derive(FromRow)]
struct StaffRow {
    employee_id: Text,
    first_name: String,
    last_name: String,
    category: String,
    designation: String,
    department: String,
    gender: Text,
    date_of_birth: Text,
    joined_on: Text,
    phone: String,
    email: String,
    address: String,
    qualification: String,
    status: String,
}

pub(in crate::data_records) async fn staff_rows(
    conn: &mut PgConnection,
    c: &Context,
) -> Result<Vec<Vec<Cell>>, sqlx::Error> {
    let rows: Vec<StaffRow> = sqlx::query_as(
        "select employee_id, first_name, last_name, category, designation, department, gender,
                date_of_birth::text as date_of_birth, joined_on::text as joined_on, phone, email, address,
                qualification, status
           from staff_member where workspace_id = $1
          order by lower(first_name) asc, lower(last_name) asc, id asc",
    )
    .bind(&c.workspace_id)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| {
            vec![
                r.employee_id.into(),
                Cell::Text(r.first_name),
                Cell::Text(r.last_name),
                Cell::Text(r.category),
                Cell::Text(r.designation),
                Cell::Text(r.department),
                r.gender.into(),
                r.date_of_birth.into(),
                r.joined_on.into(),
                Cell::Text(r.phone),
                Cell::Text(r.email),
                Cell::Text(r.address),
                Cell::Text(r.qualification),
                Cell::Text(r.status),
            ]
        })
        .collect())
}
