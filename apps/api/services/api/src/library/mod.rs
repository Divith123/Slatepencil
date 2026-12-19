//! The library: the books on the shelf, the copies with people, and how the library lends.

mod books;
mod desk;
pub mod input;
mod loan_list;
mod loans;
mod model;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use books::{BookList, Deleted};
pub use desk::{Borrower, BorrowerList};
pub use loan_list::LoanList;
pub use model::{Book, Loan, Rules};

use crate::state::AppState;

/// The library routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(books::list, books::create))
        .routes(routes!(books::remove))
        .routes(routes!(books::one, books::update))
        .routes(routes!(loan_list::list, loans::issue))
        .routes(routes!(loans::renew))
        .routes(routes!(loans::give_back))
        .routes(routes!(desk::borrowers))
        .routes(routes!(desk::rules, desk::save_rules))
}
