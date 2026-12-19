//! A field a change may leave alone, set, or clear.

use crate::http::{Field, pipe::Kept};

/// What a change says about one column: leave it (`set` is false), or write `value`, where `None`
/// is `NULL`. `null` sent for a required column is written as `NULL` and refused by the database
/// as the legacy's was.
#[derive(Debug, Clone)]
pub(in crate::hostel) struct Patch<T> {
    pub(in crate::hostel) set: bool,
    pub(in crate::hostel) value: Option<T>,
}

impl<T> Patch<T> {
    fn of(field: Field<'_>, read: impl FnOnce(&serde_json::Value) -> Option<T>) -> Self {
        match field {
            Field::Missing => Self {
                set: false,
                value: None,
            },
            Field::Null => Self {
                set: true,
                value: None,
            },
            Field::Set(value) => Self {
                set: true,
                value: read(value),
            },
        }
    }
}

impl Patch<String> {
    /// A text column.
    pub(in crate::hostel) fn text(kept: &Kept, name: &str) -> Self {
        Self::of(kept.field(name), |v| v.as_str().map(str::to_owned))
    }

    /// A text column written in upper case.
    pub(in crate::hostel) fn upper(kept: &Kept, name: &str) -> Self {
        Self::of(kept.field(name), |v| v.as_str().map(str::to_uppercase))
    }
}

impl Patch<bool> {
    /// A flag column.
    pub(in crate::hostel) fn flag(kept: &Kept, name: &str) -> Self {
        Self::of(kept.field(name), serde_json::Value::as_bool)
    }
}

impl Patch<i32> {
    /// A whole-number column.
    pub(in crate::hostel) fn whole(kept: &Kept, name: &str) -> Self {
        Self::of(kept.field(name), |v| {
            v.as_i64().and_then(|n| i32::try_from(n).ok())
        })
    }
}
