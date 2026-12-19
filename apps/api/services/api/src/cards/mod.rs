//! ID cards: who holds one, what each opens, and issuing, replacing, withdrawing and printing them;
//! the templates and zones they are made from; and the scans at the doors.
//!
//! A card's QR code carries only the card's id and a keyed signature of the institution and the
//! card ([`domain_campus::cards`]). Whether a card opens a door is worked out afresh on every scan
//! from the card as it is now, under a shared lock on its row, so a withdrawal is final the moment
//! it commits.

mod doors;
mod history;
pub mod input;
mod lifecycle;
mod list;
mod model;
mod policy;
mod templates;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use doors::scan_log::{CardScan, CardScanList, CardScansToday, ScanZoneList};
pub use doors::scans::{CardScanResult, ScannedHolder};
pub use doors::zones::CardZoneList;
pub use history::log::{CardEvent, CardEventList};
pub use lifecycle::withdraw::{CardPrint, CardPrintList};
pub use list::{CardHolder, CardHolderList, CardList, HeldCard};
pub use model::{CardAccessWindow, CardCredential, CardTemplate, CardZone};
pub use templates::CardTemplateList;

use crate::state::AppState;

/// The cards routes: the cards, their templates and zones, the log, and the scans at the doors.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list::list, lifecycle::issue::issue))
        .routes(routes!(list::holders))
        .routes(routes!(lifecycle::withdraw::print))
        .routes(routes!(list::one))
        .routes(routes!(lifecycle::replace::replace))
        .routes(routes!(lifecycle::withdraw::withdraw))
        .routes(routes!(doors::access::set_access))
        .routes(routes!(templates::templates, templates::add_template))
        .routes(routes!(templates::save_template))
        .routes(routes!(templates::retire_template))
        .routes(routes!(templates::restore_template))
        .routes(routes!(doors::zones::zones, doors::zones::add_zone))
        .routes(routes!(doors::zones::save_zone))
        .routes(routes!(doors::zones::retire_zone))
        .routes(routes!(doors::zones::restore_zone))
        .routes(routes!(history::log::log))
        .routes(routes!(doors::scan_log::zones))
        .routes(routes!(doors::scan_log::today))
        .routes(routes!(doors::scan_log::list))
        .routes(routes!(doors::scans::verify))
}
