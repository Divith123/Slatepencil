//! Who may do what: the role table, permission checks and the sign-in cookie.
//!
//! No I/O happens here. The API crate reads the session and the membership from the database and
//! asks this crate whether the answer allows the request.
//!
//! - [`roles`]: the single definition of roles and permissions: the retired API's generated table, and by hand the modules built since.
//! - [`cookie`]: reading better-auth's signed session cookie, byte-compatible with the legacy.
//! - [`policy`]: the decision every route makes before it touches data.

#![forbid(unsafe_code)]

pub mod cookie;
pub mod policy;
pub mod roles;

pub use roles::{
    DEFAULT_ROLE, OWNER_ROLE, PORTAL_ROLE, Permission, RoleDefinition, can, find_role,
    is_portal_role, permissions_of,
};
