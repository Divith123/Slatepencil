//! Certificates: the fields a template's wording may use, filling it in, numbering, the code
//! anyone checks a certificate with, and the hash that proves the register still says what was
//! signed.
//!
//! Nothing here touches a database, the clock or a random source: the API passes in the facts.

mod code;
mod fields;
mod seal;

pub use code::{
    CODE_ALPHABET, CODE_LENGTH, certificate_number, fingerprint_of, format_code, new_code,
    read_code,
};
pub use fields::{
    CERTIFICATE_FIELDS, CERTIFICATE_KIND_IDS, FieldInfo, Values, fields_in, fill_certificate,
    is_prefix, long_date, mid_sentence, missing_fields, missing_sentence, unknown_fields,
};
pub use seal::{SealedContent, seal_of};
