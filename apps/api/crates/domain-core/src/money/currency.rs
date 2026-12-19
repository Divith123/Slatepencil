//! What ICU knows about a currency: its decimals and the sign people write before an amount.

use super::currency_data::CURRENCIES;

/// A currency row as the generated table holds it.
pub(super) struct Row {
    pub(super) exponent: u32,
    pub(super) prefix: String,
    pub(super) narrow: String,
    pub(super) narrow_inr: String,
}

/// An ISO 4217 shape: three ASCII letters. `Intl` accepts any such code, known or not.
pub(super) fn is_well_formed(code: &str) -> bool {
    code.len() == 3 && code.bytes().all(|b| b.is_ascii_alphabetic())
}

/// The row for `code`, or `None` when the code is not even shaped like a currency.
///
/// An unknown but well-formed code (`ZZZ`) behaves as `Intl` does: two decimals, printed as its
/// own code followed by a no-break space.
pub(super) fn lookup(code: &str) -> Option<Row> {
    if !is_well_formed(code) {
        return None;
    }
    let upper = code.to_ascii_uppercase();
    Some(
        CURRENCIES
            .binary_search_by_key(&upper.as_str(), |row| row.0)
            .ok()
            .and_then(|i| CURRENCIES.get(i))
            .map_or_else(
                || Row {
                    exponent: 2,
                    prefix: format!("{upper}\u{a0}"),
                    narrow: upper.clone(),
                    narrow_inr: upper.clone(),
                },
                |&(_, exponent, prefix, narrow, narrow_inr)| Row {
                    exponent,
                    prefix: prefix.to_owned(),
                    narrow: narrow.to_owned(),
                    narrow_inr: narrow_inr.to_owned(),
                },
            ),
    )
}

/// How many decimals the currency has: two for most, none for the yen, three for the dinar.
///
/// A code that is not three letters gets two, as it did in the legacy API.
///
/// ```
/// use domain_core::money::currency_exponent;
///
/// assert_eq!(currency_exponent("USD"), 2);
/// assert_eq!(currency_exponent("JPY"), 0);
/// assert_eq!(currency_exponent("KWD"), 3);
/// assert_eq!(currency_exponent("not a code"), 2);
/// ```
#[must_use]
pub fn currency_exponent(currency: &str) -> u32 {
    lookup(currency).map_or(2, |row| row.exponent)
}

/// The sign people write before an amount: `$`, `₹`, `€`; the code itself when there is none.
///
/// ```
/// use domain_core::money::currency_symbol;
///
/// assert_eq!(currency_symbol("INR"), "₹");
/// assert_eq!(currency_symbol("EUR"), "€");
/// assert_eq!(currency_symbol("not a code"), "not a code");
/// ```
#[must_use]
pub fn currency_symbol(currency: &str) -> String {
    match lookup(currency) {
        Some(row) if currency == "INR" => row.narrow_inr,
        Some(row) => row.narrow,
        None => currency.to_owned(),
    }
}
