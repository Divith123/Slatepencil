//! The decorators of a DTO field, as data.

use serde_json::{Map, Value};

use crate::http::Field;

/// One constraint decorator.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Test {
    IsString,
    MaxLength(usize),
    IsIn(&'static [&'static str]),
    Uuid,
    Int,
    Min(i64),
    Max(i64),
    Boolean,
    /// `@IsIsoDate()`: text shaped `YYYY-MM-DD`.
    IsoDate,
    /// `@IsNumberLike()`: a finite number, or text holding one (`12`, `1.5`, `1,5`).
    NumberLike,
    /// `@IsTextOrTexts()`: one line of text, or a list of lines.
    TextOrTexts,
    Array,
    ArrayMax(usize),
    ArrayNotEmpty,
    /// `@IsNotEmpty()`: not `""`, `null` or absent.
    NotEmpty,
    /// `@IsClockTime()`: a time of day written `HH:MM` on a 24-hour clock.
    ClockTime,
    /// `@IsObject()`: a JSON object (a list is not one).
    Object,
    /// `@IsString({ each: true })`: every entry of a list (or the value itself when it is not a list).
    EachString,
    /// `@MaxLength(n, { each: true })`: every entry of a list is at most `n` characters.
    EachMaxLength(usize),
    /// `@IsUUID("all", { each: true })`.
    EachUuid,
    /// `@IsNumberOrText()`: `null`, a finite number, or text of at most 40 UTF-16 units.
    NumberOrText,
    /// `@Matches(pattern)`: text the pattern accepts.
    Matches(fn(&str) -> bool),
}

/// A constraint and the message the DTO gave it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Check {
    pub test: Test,
    pub message: Option<&'static str>,
}

impl Check {
    pub(crate) const fn new(test: Test) -> Self {
        Self {
            test,
            message: None,
        }
    }

    pub(crate) const fn said(test: Test, message: &'static str) -> Self {
        Self {
            test,
            message: Some(message),
        }
    }
}

/// A field as the DTO declared it. The flags are the decorators the field carries, one for one.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Copy)]
pub(crate) struct Prop {
    pub name: &'static str,
    /// `@IsOptional()`.
    pub optional: bool,
    /// `@ValidateIf(...)`: the field is judged only when this says so.
    pub valid_if: Option<fn(Option<&Value>) -> bool>,
    /// `@BlankIsAbsent()`.
    pub blank_absent: bool,
    /// `@Trim()`.
    pub trim: bool,
    /// `@Type(() => Number)`.
    pub number: bool,
    /// The constraints in the order they are written, top to bottom.
    pub checks: &'static [Check],
    /// `@ValidateNested({ each: true }) @Type(() => Class)`: what each entry (or the object) holds.
    pub nested: Option<&'static [Prop]>,
}

impl Prop {
    pub(crate) const fn new(name: &'static str, checks: &'static [Check]) -> Self {
        Self {
            name,
            optional: false,
            valid_if: None,
            blank_absent: false,
            trim: false,
            number: false,
            checks,
            nested: None,
        }
    }

    pub(crate) const fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    pub(crate) const fn trim(mut self) -> Self {
        self.trim = true;
        self
    }

    pub(crate) const fn number(mut self) -> Self {
        self.number = true;
        self
    }

    pub(crate) const fn blank_absent(mut self) -> Self {
        self.blank_absent = true;
        self
    }

    pub(crate) const fn valid_if(mut self, when: fn(Option<&Value>) -> bool) -> Self {
        self.valid_if = Some(when);
        self
    }

    pub(crate) const fn nested(mut self, props: &'static [Prop]) -> Self {
        self.nested = Some(props);
        self
    }
}

/// `@ValidateIf((_, value) => value !== null)`.
pub(crate) fn not_null(value: Option<&Value>) -> bool {
    !matches!(value, Some(Value::Null))
}

/// `@ValidateIf((_, value) => value !== null && value !== "")`.
pub(crate) fn not_null_or_blank(value: Option<&Value>) -> bool {
    not_null(value) && value.and_then(Value::as_str) != Some("")
}

/// `@IsOptional() @IsString() @MaxLength(max)`, as most text fields are declared.
macro_rules! text {
    ($name:literal, $max:literal) => {
        $crate::http::pipe::Prop::new(
            $name,
            &[
                $crate::http::pipe::Check::new($crate::http::pipe::Test::IsString),
                $crate::http::pipe::Check::new($crate::http::pipe::Test::MaxLength($max)),
            ],
        )
        .optional()
    };
}
pub(crate) use text;

/// What the pipe kept of a body: only the declared fields, trimmed and read as their types.
#[derive(Debug, Clone, Default)]
pub(crate) struct Kept(pub Map<String, Value>);

impl Kept {
    pub(crate) fn field(&self, name: &str) -> Field<'_> {
        match self.0.get(name) {
            None => Field::Missing,
            Some(Value::Null) => Field::Null,
            Some(value) => Field::Set(value),
        }
    }

    pub(crate) fn text(&self, name: &str) -> Option<&str> {
        self.0.get(name).and_then(Value::as_str)
    }

    pub(crate) fn whole(&self, name: &str) -> Option<i64> {
        self.0.get(name).and_then(Value::as_i64)
    }

    pub(crate) fn flag(&self, name: &str) -> Option<bool> {
        self.0.get(name).and_then(Value::as_bool)
    }

    pub(crate) fn list(&self, name: &str) -> Option<&Vec<Value>> {
        self.0.get(name).and_then(Value::as_array)
    }

    pub(crate) fn into_value(self) -> Value {
        Value::Object(self.0)
    }
}
