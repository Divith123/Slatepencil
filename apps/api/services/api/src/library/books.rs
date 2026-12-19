//! The catalogue: books searched, added, changed and taken off the shelf.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_campus::library::{BookFields, copies_available, settle_book};
use persistence::tenant::TenantTx;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    input,
    model::{self, BOOK_COLUMNS, Book, book_missing},
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, Page, PageBounds, Params, like_pattern, record_id, search_text},
    shared::policies::{LibraryDelete, LibraryEdit, LibraryView},
    state::AppState,
};

/// A page of the catalogue.
#[derive(Debug, Serialize, ToSchema)]
pub struct BookList {
    /// The books on this page, in catalogue order.
    pub books: Vec<Book>,
    /// How many match in all.
    pub total: i64,
}

/// A book taken off the shelf.
#[derive(Debug, Serialize, ToSchema)]
pub struct Deleted {
    /// Always true.
    pub deleted: bool,
}

impl From<&Book> for BookFields {
    fn from(b: &Book) -> Self {
        Self {
            title: b.title.clone(),
            author: b.author.clone(),
            isbn: b.isbn.clone(),
            category: b.category.clone(),
            copies_total: b.copies_total,
        }
    }
}

/// Books, searched by title, author or ISBN, filtered by category and paged.
#[utoipa::path(
    get,
    path = "/v1/library/books",
    tag = "library",
    params(
        ("q" = Option<String>, Query, description = "Part of a title, author or ISBN (at most 80 characters)"),
        ("category" = Option<String>, Query, description = "textbook, reference, fiction, non-fiction or competition"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = BookList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn list(
    State(state): State<AppState>,
    access: Permitted<LibraryView>,
    params: Params,
) -> Result<Json<BookList>, AppError> {
    let query = input::query(&params, input::books_query)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let search = search_text(query.text("q"));
    let category = query.text("category");
    let filter = "b.workspace_id = $1 and ($2::text is null or b.category = $2)
        and ($3::text is null or lower(b.title) like $3 or lower(b.author) like $3 or lower(b.isbn) like $3)";
    let pattern = (!search.is_empty()).then(|| like_pattern(&search));
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let books = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {BOOK_COLUMNS} from library_book b where {filter}
          order by b.position, b.title, b.id limit $4 offset $5"
    )))
    .bind(&access.workspace_id)
    .bind(category)
    .bind(&pattern)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from library_book b where {filter}"
    )))
    .bind(&access.workspace_id)
    .bind(category)
    .bind(&pattern)
    .fetch_one(&mut *conn)
    .await?;
    Ok(Json(BookList { books, total }))
}

/// Add a book to the catalogue, at its end.
#[utoipa::path(
    post,
    path = "/v1/library/books",
    tag = "library",
    request_body(content = Value, description = "title; author?, isbn?, category?, copiesTotal?"),
    responses(
        (status = 201, body = Book),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "A book with that title is already on the shelf", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn create(
    State(state): State<AppState>,
    access: Permitted<LibraryEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<Book>), AppError> {
    let wanted = input::book_input(&input::book_body(&body)?);
    let fields = settle_book(None, &wanted).map_err(ApiError::invalid)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into library_book (id, workspace_id, title, author, isbn, category, copies_total, copies_available, position)
         select $1, $2, $3, $4, $5, $6, $7, $7, coalesce(max(position), -1) + 1 from library_book where workspace_id = $2",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(&fields.title)
    .bind(&fields.author)
    .bind(&fields.isbn)
    .bind(&fields.category)
    .bind(fields.copies_total)
    .execute(&mut *conn)
    .await?;
    let book = model::book(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(book)))
}

/// One book.
#[utoipa::path(
    get,
    path = "/v1/library/books/{id}",
    tag = "library",
    params(("id" = String, Path, description = "The book")),
    responses(
        (status = 200, body = Book),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn one(
    State(state): State<AppState>,
    access: Permitted<LibraryView>,
    Path(id): Path<String>,
) -> Result<Json<Book>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    Ok(Json(
        model::book(tx.conn(), &access.workspace_id, &id).await?,
    ))
}

/// Change a book. The copies it owns may not fall below the copies that are out.
#[utoipa::path(
    patch,
    path = "/v1/library/books/{id}",
    tag = "library",
    params(("id" = String, Path, description = "The book")),
    request_body(content = Value, description = "title; author?, isbn?, category?, copiesTotal? (an author or ISBN not sent is cleared)"),
    responses(
        (status = 200, body = Book),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "More copies are out than it would own, or the title is taken", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn update(
    State(state): State<AppState>,
    access: Permitted<LibraryEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<Book>, AppError> {
    record_id(&id)?;
    let wanted = input::book_input(&input::book_body(&body)?);
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    // Held as lending holds it, so a loan or a return cannot change the count in between.
    sqlx::query("select 1 from library_book where workspace_id = $1 and id = $2 for update")
        .bind(&access.workspace_id)
        .bind(&id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(book_missing)?;
    let before = model::book(conn, &access.workspace_id, &id).await?;
    let fields =
        settle_book(Some(&BookFields::from(&before)), &wanted).map_err(ApiError::invalid)?;
    let out = before.copies_total - before.copies_available;
    let available = copies_available(fields.copies_total, out)
        .map_err(|sentence| ApiError::conflict("copies-lent", sentence))?;
    sqlx::query(
        "update library_book set title = $2, author = $3, isbn = $4, category = $5, copies_total = $6,
                copies_available = $7, updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(&id)
    .bind(&fields.title)
    .bind(&fields.author)
    .bind(&fields.isbn)
    .bind(&fields.category)
    .bind(fields.copies_total)
    .bind(available)
    .execute(&mut *conn)
    .await?;
    let book = model::book(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(book))
}

/// Take a book off the shelf, with every loan it has had. Refused while a copy is out.
#[utoipa::path(
    post,
    path = "/v1/library/books/delete",
    tag = "library",
    request_body(content = Value, description = "id"),
    responses(
        (status = 200, body = Deleted),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Copies are still out", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn remove(
    State(state): State<AppState>,
    access: Permitted<LibraryDelete>,
    JsonBody(body): JsonBody,
) -> Result<Json<Deleted>, AppError> {
    let checked = input::id_body(&body)?;
    let id = checked.text("id").unwrap_or_default();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    // The row is held as lending holds it, so a copy cannot go out between the check and the delete.
    sqlx::query("select 1 from library_book where workspace_id = $1 and id = $2 for update")
        .bind(&access.workspace_id)
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(book_missing)?;
    let open: bool = sqlx::query_scalar(
        "select exists (select 1 from library_loan where book_id = $1 and returned_on is null)",
    )
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    if open {
        return Err(ApiError::conflict(
            "copies-out",
            "Some copies are still out. Take them back before removing it.",
        )
        .into());
    }
    sqlx::query("delete from library_book where id = $1")
        .bind(id)
        .execute(&mut *conn)
        .await?;
    tx.commit().await?;
    Ok(Json(Deleted { deleted: true }))
}
