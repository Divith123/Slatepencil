//! The classes and the library catalogue.

use sqlx::{FromRow, PgConnection};

use domain_institution::exports::Cell;

use crate::data_records::context::Context;

pub(in crate::data_records) fn class_columns(c: &Context) -> Vec<String> {
    vec![
        c.heading("{Group}"),
        "Stage".to_owned(),
        c.heading("{Section}"),
        "Capacity".to_owned(),
    ]
}

pub(in crate::data_records) fn book_columns() -> Vec<String> {
    [
        "Title",
        "Author",
        "ISBN",
        "Category",
        "Copies",
        "Copies available",
    ]
    .map(str::to_owned)
    .to_vec()
}

/// One row for each section of each class, and one for a class that has none.
pub(in crate::data_records) async fn count_classes(
    conn: &mut PgConnection,
    c: &Context,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "select count(*) from school_class c left join class_section s on s.class_id = c.id
          where c.workspace_id = $1",
    )
    .bind(&c.workspace_id)
    .fetch_one(conn)
    .await
}

pub(in crate::data_records) async fn count_books(
    conn: &mut PgConnection,
    c: &Context,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("select count(*) from library_book where workspace_id = $1")
        .bind(&c.workspace_id)
        .fetch_one(conn)
        .await
}

#[derive(FromRow)]
struct ClassRow {
    name: String,
    stage: Option<String>,
    section: Option<String>,
    capacity: Option<i32>,
}

pub(in crate::data_records) async fn class_rows(
    conn: &mut PgConnection,
    c: &Context,
) -> Result<Vec<Vec<Cell>>, sqlx::Error> {
    let rows: Vec<ClassRow> = sqlx::query_as(
        "select c.name, c.stage, s.name as section, s.capacity
           from school_class c left join class_section s on s.class_id = c.id
          where c.workspace_id = $1
          order by c.position asc, lower(c.name) asc, c.id asc, lower(s.name) asc, s.id asc",
    )
    .bind(&c.workspace_id)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| {
            vec![
                Cell::Text(r.name),
                r.stage.into(),
                r.section.into(),
                r.capacity.into(),
            ]
        })
        .collect())
}

#[derive(FromRow)]
struct BookRow {
    title: String,
    author: String,
    isbn: String,
    category: String,
    copies_total: i32,
    copies_available: i32,
}

pub(in crate::data_records) async fn book_rows(
    conn: &mut PgConnection,
    c: &Context,
) -> Result<Vec<Vec<Cell>>, sqlx::Error> {
    let rows: Vec<BookRow> = sqlx::query_as(
        "select title, author, isbn, category, copies_total, copies_available
           from library_book where workspace_id = $1
          order by lower(title) asc, id asc",
    )
    .bind(&c.workspace_id)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| {
            vec![
                Cell::Text(r.title),
                Cell::Text(r.author),
                Cell::Text(r.isbn),
                Cell::Text(r.category),
                Cell::Int(i64::from(r.copies_total)),
                Cell::Int(i64::from(r.copies_available)),
            ]
        })
        .collect())
}
