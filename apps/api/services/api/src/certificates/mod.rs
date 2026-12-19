//! Certificates: an institution's templates for each kind of certificate, the register of those
//! prepared, issued and revoked, and the public check by the code printed on each.
//!
//! A template is the institution's wording, kept in versions; a certificate is prepared from a
//! template for one person, then issued by someone who signs for the institution. Issuing freezes
//! the wording, gives it its number and a code anyone can check it with; after that it can only be
//! revoked or replaced.

mod check;
mod dto;
pub mod input;
mod issuing;
mod model;
mod policy;
mod register;
mod wording;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use check::{CertificateCheck, CertificateCheckEnvelope};
pub use dto::{
    Certificate, CertificateCan, CertificateDetail, CertificateEnvelope, CertificateList,
    CertificateReplacedBy, CertificateReplaces, CertificateRequestRef, CertificateSignatory,
    CertificateStudent, CertificateTemplateRef, CertificateVerification,
};
pub use register::{CertificateCounts, CertificatePaper, PaperInstitution};
pub use wording::template_model::{
    CertificateTemplate, CertificateTemplateDetail, TemplateEnvelope, TemplateList, TemplateVersion,
};

use crate::state::AppState;

/// The certificate routes: templates, the register, signing, and the public check.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(check::check))
        .routes(routes!(
            wording::templates::list,
            wording::templates::create
        ))
        .routes(routes!(wording::templates::get, wording::templates::update))
        .routes(routes!(wording::templates::archive))
        .routes(routes!(register::list, issuing::drafts::prepare))
        .routes(routes!(register::counts))
        .routes(routes!(
            register::get,
            issuing::drafts::change,
            issuing::drafts::discard
        ))
        .routes(routes!(register::paper))
        .routes(routes!(issuing::issue::issue))
        .routes(routes!(issuing::revoke::revoke))
        .routes(routes!(issuing::drafts::reissue))
}
