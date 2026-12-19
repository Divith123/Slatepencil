//! Files and pictures people put on a record or on their own account: what may be kept, under what
//! name, as what type, and how a download is named.
//!
//! Nothing here reads a file system or a bucket. The API hands over the bytes it received and
//! learns whether they may be kept; the rules are those of the legacy `records/files/files.ts` and
//! `storage/image-data-url.ts`, held to them by `tests/documents/files.rs`.

mod checks;
mod codec;
mod image;
mod names;

pub use checks::{ALLOWED_EXTENSIONS, FILE_MAX_BYTES, FileCheck, check_file};
pub use codec::{decode_uri_component, encode_uri_component, node_base64};
pub use image::{ImageAsset, SVG_MAX_BYTES, read_image_data_url};
pub use names::{attachment_header, clean_file_name, public_url_of, storage_key};
