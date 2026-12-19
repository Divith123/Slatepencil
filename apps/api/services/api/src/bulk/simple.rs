//! The small imports: subjects, books and bus seats.

use std::collections::{HashMap, HashSet};
use std::future::Future;

use domain_operations::bulk::{
    BOOKS_MAX_ROWS, ParsedBookRow, ParsedSubjectRow, ParsedTransportRow, RowProblem,
    SUBJECTS_MAX_ROWS, TRANSPORT_MAX_ROWS, book_row, refuse_repeats, subject_row, transport_row,
};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use super::engine::run::{Importer, Planned};
use crate::{error::AppError, extract::access::Access};

fn ids(count: usize) -> Vec<String> {
    (0..count).map(|_| Uuid::new_v4().to_string()).collect()
}

/// The lower-cased values a query returns, for "the institution already has it".
async fn stored(
    conn: &mut PgConnection,
    sql: &'static str,
    workspace: &str,
) -> Result<HashSet<String>, sqlx::Error> {
    let found: Vec<String> = sqlx::query_scalar(sql)
        .bind(workspace)
        .fetch_all(conn)
        .await?;
    Ok(found.into_iter().collect())
}

fn listed_twice(name: &str) -> String {
    format!("{name} is listed twice.")
}

/// Subjects from spreadsheet rows. A subject the institution already teaches is left as it is.
pub(super) struct Subjects;

impl Importer for Subjects {
    type Setup = ();
    type Row = ParsedSubjectRow;
    type Plan = Vec<ParsedSubjectRow>;
    const KIND: &'static str = "subjects";
    const NOUN: &'static str = "subjects";
    const MAX_ROWS: usize = SUBJECTS_MAX_ROWS;
    const RACED: &'static str =
        "Someone added one of these {subject.many} while this ran. Try again.";

    fn setup(
        &self,
        _: &mut PgConnection,
        _: &Access,
    ) -> impl Future<Output = Result<(), AppError>> + Send {
        std::future::ready(Ok(()))
    }

    fn parse(&self, (): &(), raw: &Value, index: usize, _: i64) -> Result<Self::Row, RowProblem> {
        subject_row(raw, index)
    }

    async fn plan(
        &self,
        conn: &mut PgConnection,
        access: &Access,
        (): &(),
        rows: Vec<Self::Row>,
    ) -> Result<Planned<Self::Plan>, AppError> {
        let have = stored(
            conn,
            "select lower(name) from subject where workspace_id = $1",
            &access.workspace_id,
        )
        .await?;
        let (kept, problems) = refuse_repeats(
            rows,
            |r| r.line,
            |r| Some(r.name.clone()),
            &HashSet::new(),
            listed_twice,
        );
        let kept_count = kept.len();
        let fresh: Vec<_> = kept
            .into_iter()
            .filter(|r| !have.contains(&r.name.to_lowercase()))
            .collect();
        Ok(Planned {
            valid: fresh.len(),
            to_create: fresh.len(),
            to_write: fresh.len(),
            already_there: kept_count - fresh.len(),
            problems,
            data: fresh,
        })
    }

    async fn write(
        &self,
        conn: &mut PgConnection,
        access: &Access,
        fresh: &Self::Plan,
    ) -> Result<usize, AppError> {
        let done = sqlx::query(
            "insert into subject (id, workspace_id, name, code)
             select * from unnest($1::text[], array_fill($2::text, array[cardinality($1)]), $3::text[], $4::text[])",
        )
        .bind(ids(fresh.len()))
        .bind(&access.workspace_id)
        .bind(fresh.iter().map(|r| r.name.clone()).collect::<Vec<_>>())
        .bind(fresh.iter().map(|r| r.code.clone()).collect::<Vec<_>>())
        .execute(conn)
        .await?;
        Ok(usize::try_from(done.rows_affected()).unwrap_or(usize::MAX))
    }
}

/// Books from spreadsheet rows. A title the library already holds is left as it is.
pub(super) struct Books;

impl Importer for Books {
    type Setup = ();
    type Row = ParsedBookRow;
    type Plan = Vec<ParsedBookRow>;
    const KIND: &'static str = "books";
    const NOUN: &'static str = "books";
    const MAX_ROWS: usize = BOOKS_MAX_ROWS;
    const RACED: &'static str = "Someone added one of these books while this ran. Try again.";

    fn setup(
        &self,
        _: &mut PgConnection,
        _: &Access,
    ) -> impl Future<Output = Result<(), AppError>> + Send {
        std::future::ready(Ok(()))
    }

    fn parse(&self, (): &(), raw: &Value, index: usize, _: i64) -> Result<Self::Row, RowProblem> {
        book_row(raw, index)
    }

    async fn plan(
        &self,
        conn: &mut PgConnection,
        access: &Access,
        (): &(),
        rows: Vec<Self::Row>,
    ) -> Result<Planned<Self::Plan>, AppError> {
        let have = stored(
            conn,
            "select lower(title) from library_book where workspace_id = $1",
            &access.workspace_id,
        )
        .await?;
        let (kept, problems) = refuse_repeats(
            rows,
            |r| r.line,
            |r| Some(r.title.clone()),
            &HashSet::new(),
            listed_twice,
        );
        let kept_count = kept.len();
        let fresh: Vec<_> = kept
            .into_iter()
            .filter(|r| !have.contains(&r.title.to_lowercase()))
            .collect();
        Ok(Planned {
            valid: fresh.len(),
            to_create: fresh.len(),
            to_write: fresh.len(),
            already_there: kept_count - fresh.len(),
            problems,
            data: fresh,
        })
    }

    async fn write(
        &self,
        conn: &mut PgConnection,
        access: &Access,
        fresh: &Self::Plan,
    ) -> Result<usize, AppError> {
        let copies: Vec<i32> = fresh
            .iter()
            .map(|r| i32::try_from(r.copies).unwrap_or(i32::MAX))
            .collect();
        let done = sqlx::query(
            "insert into library_book (id, workspace_id, title, author, isbn, category, copies_total, copies_available)
             select * from unnest($1::text[], array_fill($2::text, array[cardinality($1)]), $3::text[], $4::text[],
                                  $5::text[], $6::text[], $7::int[], $7::int[])",
        )
        .bind(ids(fresh.len()))
        .bind(&access.workspace_id)
        .bind(fresh.iter().map(|r| r.title.clone()).collect::<Vec<_>>())
        .bind(fresh.iter().map(|r| r.author.clone()).collect::<Vec<_>>())
        .bind(fresh.iter().map(|r| r.isbn.clone()).collect::<Vec<_>>())
        .bind(fresh.iter().map(|r| r.category.to_owned()).collect::<Vec<_>>())
        .bind(copies)
        .execute(conn)
        .await?;
        Ok(usize::try_from(done.rows_affected()).unwrap_or(usize::MAX))
    }
}

/// A seat to add: a student on a route, at one of its stops.
pub(super) struct Seat {
    student: String,
    route: String,
    stop: Option<String>,
}

/// What the seats are set against: the institution's students, routes, stops and seats.
struct Lookups {
    student_by_number: HashMap<String, String>,
    route_by_code: HashMap<String, String>,
    stop_by_name: HashMap<(String, String), String>,
    seated: HashSet<(String, String)>,
}

async fn lookups(conn: &mut PgConnection, ws: &str) -> Result<Lookups, sqlx::Error> {
    let students: Vec<(String, String)> = sqlx::query_as(
        "select lower(admission_number), id from student where workspace_id = $1 and admission_number is not null",
    )
    .bind(ws)
    .fetch_all(&mut *conn)
    .await?;
    let routes: Vec<(String, String)> =
        sqlx::query_as("select upper(code), id from transport_route where workspace_id = $1")
            .bind(ws)
            .fetch_all(&mut *conn)
            .await?;
    let stops: Vec<(String, String, String)> = sqlx::query_as(
        "select s.route_id, lower(s.name), s.id from transport_stop s
           join transport_route r on r.id = s.route_id where r.workspace_id = $1",
    )
    .bind(ws)
    .fetch_all(&mut *conn)
    .await?;
    let seated: Vec<(String, String)> = sqlx::query_as(
        "select route_id, student_id from transport_allocation where workspace_id = $1",
    )
    .bind(ws)
    .fetch_all(&mut *conn)
    .await?;
    Ok(Lookups {
        student_by_number: students.into_iter().collect(),
        route_by_code: routes.into_iter().collect(),
        stop_by_name: stops.into_iter().map(|(r, n, id)| ((r, n), id)).collect(),
        seated: seated.into_iter().collect(),
    })
}

/// Finds the student, the route and the stop a row names, or says what is missing.
fn seat_of(row: &ParsedTransportRow, known: &Lookups) -> Result<Seat, String> {
    let student = known
        .student_by_number
        .get(&row.admission_number.to_lowercase())
        .ok_or_else(|| {
            format!(
                "No one has the {{idNumber}} \"{}\". Add them first.",
                domain_core::text::escape_braces(&row.admission_number)
            )
        })?;
    let route = known.route_by_code.get(&row.route_code).ok_or_else(|| {
        format!(
            "Route \"{}\" is not on the road. Add it first.",
            row.route_code
        )
    })?;
    let stop = if row.stop_name.is_empty() {
        None
    } else {
        let found = known
            .stop_by_name
            .get(&(route.clone(), row.stop_name.to_lowercase()))
            .ok_or_else(|| {
                format!(
                    "Route \"{}\" has no stop called \"{}\".",
                    row.route_code, row.stop_name
                )
            })?;
        Some(found.clone())
    };
    Ok(Seat {
        student: student.clone(),
        route: route.clone(),
        stop,
    })
}

/// Seats from spreadsheet rows: a person on a route, at one of its stops.
pub(super) struct Transport;

impl Importer for Transport {
    type Setup = ();
    type Row = ParsedTransportRow;
    type Plan = Vec<Seat>;
    const KIND: &'static str = "transport";
    const NOUN: &'static str = "seats";
    const MAX_ROWS: usize = TRANSPORT_MAX_ROWS;
    const RACED: &'static str = "Someone added one of these seats while this ran. Try again.";

    fn setup(
        &self,
        _: &mut PgConnection,
        _: &Access,
    ) -> impl Future<Output = Result<(), AppError>> + Send {
        std::future::ready(Ok(()))
    }

    fn parse(&self, (): &(), raw: &Value, index: usize, _: i64) -> Result<Self::Row, RowProblem> {
        transport_row(raw, index)
    }

    async fn plan(
        &self,
        conn: &mut PgConnection,
        access: &Access,
        (): &(),
        rows: Vec<Self::Row>,
    ) -> Result<Planned<Self::Plan>, AppError> {
        let known = lookups(conn, &access.workspace_id).await?;
        let (kept, mut problems) = refuse_repeats(
            rows,
            |r| r.line,
            |r| Some(format!("{}:{}", r.route_code, r.admission_number)),
            &HashSet::new(),
            listed_twice,
        );
        let (mut already_there, mut fresh) = (0, Vec::new());
        for row in kept {
            match seat_of(&row, &known) {
                Err(message) => problems.push(RowProblem {
                    line: row.line,
                    message,
                }),
                Ok(seat)
                    if known
                        .seated
                        .contains(&(seat.route.clone(), seat.student.clone())) =>
                {
                    already_there += 1;
                }
                Ok(seat) => fresh.push(seat),
            }
        }
        Ok(Planned {
            valid: fresh.len(),
            to_create: fresh.len(),
            to_write: fresh.len(),
            already_there,
            problems,
            data: fresh,
        })
    }

    async fn write(
        &self,
        conn: &mut PgConnection,
        access: &Access,
        fresh: &Self::Plan,
    ) -> Result<usize, AppError> {
        let done = sqlx::query(
            "insert into transport_allocation (id, workspace_id, student_id, route_id, stop_id)
             select * from unnest($1::text[], array_fill($2::text, array[cardinality($1)]), $3::text[], $4::text[], $5::text[])",
        )
        .bind(ids(fresh.len()))
        .bind(&access.workspace_id)
        .bind(fresh.iter().map(|s| s.student.clone()).collect::<Vec<_>>())
        .bind(fresh.iter().map(|s| s.route.clone()).collect::<Vec<_>>())
        .bind(fresh.iter().map(|s| s.stop.clone()).collect::<Vec<_>>())
        .execute(conn)
        .await?;
        Ok(usize::try_from(done.rows_affected()).unwrap_or(usize::MAX))
    }
}
