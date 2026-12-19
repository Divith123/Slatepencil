//! Forms, their fields and submissions: forms, surveys, polls and consent requests.
//!
//! `forms.view` lists them and `forms.edit` writes them, but the answers to a form are read only by
//! whoever wrote it, the reviewers it names and those who may delete forms (`forms.delete`), who
//! alone can erase answers. A published form is frozen as a numbered version; parents answer for
//! their own children in the portal.

mod answers;
mod authoring;
mod list;
mod model;
mod parents;
mod policy;
pub mod request;
mod sending;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use answers::responses::{Erased, Response, ResponseList, Summary};
pub use list::{FormCounts, FormList};
pub use model::{Form, FormDetail, FormEnvelope, NameRef};
pub use parents::portal_model::{PortalForm, PortalFormEnvelope, PortalFormItem, PortalFormList};
pub use sending::audience::Added;
pub use sending::recipients::{PersonRef, Recipient, RecipientCounts, RecipientList};

use crate::state::AppState;

/// The form routes, and the portal routes a parent answers them by.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list::list, authoring::write::create))
        .routes(routes!(
            sending::lifecycle::remove,
            list::get,
            authoring::write::update
        ))
        .routes(routes!(sending::lifecycle::close))
        .routes(routes!(answers::responses::erase))
        .routes(routes!(sending::lifecycle::publish))
        .routes(routes!(sending::recipients::list))
        .routes(routes!(sending::audience::sync))
        .routes(routes!(sending::lifecycle::reopen))
        .routes(routes!(answers::responses::list))
        .routes(routes!(answers::csv::csv))
        .routes(routes!(answers::responses::summary))
        .routes(routes!(parents::portal::list))
        .routes(routes!(parents::portal::get, parents::portal::answer))
        .routes(routes!(parents::portal::withdraw))
}
