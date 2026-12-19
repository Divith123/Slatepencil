//! The `limit` and `offset` a list asks for, kept to sensible bounds.
//!
//! They arrive as text. Only whole numbers ever reach `LIMIT`/`OFFSET`: a fractional or
//! out-of-range value there is a database error, not a bad request. This reads them exactly as the
//! legacy `readPage` did: `Math.trunc(Number(text))`, anything not finite is 0, a limit of 0 means
//! "the default size".
//!
//! ```
//! use api::http::{Page, PageBounds};
//!
//! let bounds = PageBounds::default();
//! assert_eq!(Page::read(None, None, bounds), Page { limit: 100, offset: 0 });
//! assert_eq!(Page::read(Some("25"), Some("50"), bounds), Page { limit: 25, offset: 50 });
//! assert_eq!(Page::read(Some("9999"), Some("-3"), bounds), Page { limit: 200, offset: 0 });
//! assert_eq!(Page::read(Some("12.9"), Some("abc"), bounds), Page { limit: 12, offset: 0 });
//! ```

use api_contract::ApiError;

use super::{
    Rule,
    declared::{Check, Declared, Test},
    dto::{check, query_object},
};

/// `limit` as `PageQueryDto` declared it: `@IsOptional() @Type(() => Number) @IsInt() @Min(1)
/// @Max(200)`.
pub const LIMIT: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: true,
    checks: &[
        Check::said(Test::Int, "The page size must be a whole number."),
        Check::new(Test::Min(1)),
        Check::new(Test::Max(200)),
    ],
};

/// `offset` as `PageQueryDto` declared it: `@IsOptional() @Type(() => Number) @IsInt() @Min(0)`.
pub const OFFSET: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: true,
    checks: &[
        Check::said(Test::Int, "The offset must be a whole number."),
        Check::new(Test::Min(0)),
    ],
};

/// The fields of `PageQueryDto`, for a list's query rules (after its own fields).
pub const PAGE_RULES: [(&str, Rule); 2] = [
    ("limit", Rule::Declared(&LIMIT)),
    ("offset", Rule::Declared(&OFFSET)),
];

/// How big a page is when the caller does not say, and the most it may be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageBounds {
    /// Rows when the caller names no `limit`.
    pub size: i64,
    /// The most rows one request returns.
    pub max: i64,
}

impl Default for PageBounds {
    fn default() -> Self {
        Self {
            size: 100,
            max: 200,
        }
    }
}

/// A window onto a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Page {
    /// Rows to return, at least 1.
    pub limit: i64,
    /// Rows to skip.
    pub offset: i64,
}

/// JavaScript's `Math.trunc(Number(text))`, or 0 when that is not a finite number.
#[allow(clippy::cast_possible_truncation)] // the value is clamped to i64's safe range just above
fn whole(text: Option<&str>) -> i64 {
    let Some(text) = text else { return 0 };
    let number = text.trim_matches(domain_core::text::is_js_space);
    let value = if number.is_empty() {
        Some(0.0)
    } else {
        domain_core::text::js_number(number)
    };
    match value {
        Some(v) if v.is_finite() => {
            v.trunc()
                .clamp(-9_007_199_254_740_991.0, 9_007_199_254_740_991.0) as i64
        }
        _ => 0,
    }
}

impl Page {
    /// Reads and **validates** `limit` and `offset` the way the legacy page DTO did: a request that
    /// names a size or an offset outside what a list allows is a 400, not a quiet clamp. The DTO's
    /// bounds are fixed (1 to 200) whatever `bounds` a list pages by.
    ///
    /// # Errors
    ///
    /// [`ApiError::Invalid`] with the legacy's wording.
    pub fn validated(params: &super::Params, bounds: PageBounds) -> Result<Self, ApiError> {
        check(&query_object(params), &PAGE_RULES)?;
        Ok(Self::read(
            params.get("limit"),
            params.get("offset"),
            bounds,
        ))
    }

    /// Reads `limit` and `offset` from their query-string text.
    #[must_use]
    pub fn read(limit: Option<&str>, offset: Option<&str>, bounds: PageBounds) -> Self {
        let asked = whole(limit);
        Self {
            limit: bounds
                .max
                .min(1.max(if asked == 0 { bounds.size } else { asked })),
            offset: whole(offset).max(0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(pairs: &[(&str, &str)]) -> crate::http::Params {
        crate::http::Params(
            pairs
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect(),
        )
    }

    #[test]
    fn a_list_refuses_a_size_or_offset_it_cannot_serve() {
        let b = PageBounds::default();
        let message =
            |pairs: &[(&str, &str)]| Page::validated(&params(pairs), b).unwrap_err().to_string();
        assert_eq!(message(&[("limit", "0")]), "limit must not be less than 1");
        assert_eq!(message(&[("limit", "")]), "limit must not be less than 1");
        assert_eq!(
            message(&[("limit", "201")]),
            "limit must not be greater than 200"
        );
        assert_eq!(
            message(&[("limit", "2.5")]),
            "The page size must be a whole number."
        );
        // `Number("abc")` is NaN, which fails `@Max` first, as the legacy pipe reported it.
        assert_eq!(
            message(&[("limit", "abc")]),
            "limit must not be greater than 200"
        );
        assert_eq!(
            message(&[("offset", "-1")]),
            "offset must not be less than 0"
        );
        assert_eq!(
            message(&[("offset", "x")]),
            "offset must not be less than 0"
        );
        assert_eq!(
            message(&[("offset", "Infinity")]),
            "The offset must be a whole number."
        );
        assert_eq!(
            Page::validated(&params(&[("limit", "200"), ("offset", "0")]), b),
            Ok(Page {
                limit: 200,
                offset: 0
            })
        );
        assert_eq!(
            Page::validated(&params(&[]), b),
            Ok(Page {
                limit: 100,
                offset: 0
            })
        );
    }

    #[test]
    #[allow(clippy::too_many_lines)] // a table of cases
    fn limits_and_offsets_follow_the_legacy_for_odd_input() {
        let b = PageBounds::default();
        for (limit, offset, want) in [
            (
                Some(""),
                Some(""),
                Page {
                    limit: 100,
                    offset: 0,
                },
            ),
            (
                Some("0"),
                None,
                Page {
                    limit: 100,
                    offset: 0,
                },
            ),
            (
                Some("-5"),
                None,
                Page {
                    limit: 1,
                    offset: 0,
                },
            ),
            (
                Some("1e2"),
                Some("1e1"),
                Page {
                    limit: 100,
                    offset: 10,
                },
            ),
            (
                Some(" 7 "),
                Some(" 8 "),
                Page {
                    limit: 7,
                    offset: 8,
                },
            ),
            (
                Some("NaN"),
                Some("Infinity"),
                Page {
                    limit: 100,
                    offset: 0,
                },
            ),
            (
                Some("1e400"),
                None,
                Page {
                    limit: 100,
                    offset: 0,
                },
            ),
            (
                Some("0x10"),
                None,
                Page {
                    limit: 16,
                    offset: 0,
                },
            ),
            (
                Some("0b11"),
                Some("0o17"),
                Page {
                    limit: 3,
                    offset: 15,
                },
            ),
            (
                Some("0x"),
                Some("-0x5"),
                Page {
                    limit: 100,
                    offset: 0,
                },
            ),
            (
                Some("1_000"),
                Some("+5"),
                Page {
                    limit: 100,
                    offset: 5,
                },
            ),
            (
                Some("201"),
                Some("99999999999999999999"),
                Page {
                    limit: 200,
                    offset: 9_007_199_254_740_991,
                },
            ),
        ] {
            assert_eq!(Page::read(limit, offset, b), want, "{limit:?} {offset:?}");
        }
        assert_eq!(
            Page::read(Some("500"), None, PageBounds { size: 20, max: 500 }).limit,
            500
        );
    }
}
