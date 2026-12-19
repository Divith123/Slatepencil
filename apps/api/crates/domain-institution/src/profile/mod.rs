//! A person's own account: their devices and their picture. None of it concerns an institution.
//!
//! The rules of the legacy `profile/devices.ts` and `profile/pictures.ts`, plus the picture reader
//! of `profile/fields.ts`; `tests/accounts/profile.rs` holds them to the legacy on seeded input.

mod devices;
mod pictures;

pub use devices::{DeviceDto, DeviceName, SessionLike, locale_compare, name_device, to_devices};
pub use pictures::{
    PICTURE_MAX_BYTES, Picture, is_own_picture, key_of_own_picture, picture_folder, picture_key,
    read_picture,
};
