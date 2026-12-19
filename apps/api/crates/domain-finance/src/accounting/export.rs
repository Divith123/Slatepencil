//! The journal as a file for the books.

use domain_core::money::whole_units;
use serde::{Deserialize, Serialize};

use super::entry::{JournalEntry, Side};

/// One cell of a download: text, a number or nothing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Cell {
    /// Nothing (`null`).
    Empty(()),
    /// A number.
    Number(f64),
    /// Text.
    Text(String),
}

impl Cell {
    fn text(&self) -> String {
        match self {
            Self::Empty(()) => String::new(),
            Self::Number(n) => n.to_string(),
            Self::Text(t) => t.clone(),
        }
    }
}

/// The columns a journal download carries, in the institution's currency.
///
/// ```
/// use domain_finance::accounting::journal_columns;
///
/// assert_eq!(journal_columns("INR")[3], "Debit (INR)");
/// ```
#[must_use]
pub fn journal_columns(currency: &str) -> Vec<String> {
    [
        "Date".to_owned(),
        "Entry".to_owned(),
        "Account".to_owned(),
        format!("Debit ({currency})"),
        format!("Credit ({currency})"),
        "Memo".to_owned(),
    ]
    .into()
}

/// The journal as download rows: one line of an entry per row, money in whole units.
#[must_use]
pub fn journal_rows(entries: &[JournalEntry], currency: &str) -> Vec<Vec<Cell>> {
    entries
        .iter()
        .flat_map(|entry| {
            entry.lines.iter().map(move |l| {
                let money = |side| {
                    if l.side == side {
                        Cell::Number(whole_units(l.amount, currency))
                    } else {
                        Cell::Empty(())
                    }
                };
                vec![
                    Cell::Text(entry.date.clone()),
                    Cell::Text(entry.label.clone()),
                    Cell::Text(l.account.label().to_owned()),
                    money(Side::Debit),
                    money(Side::Credit),
                    Cell::Text(l.memo.clone()),
                ]
            })
        })
        .collect()
}

fn field(cell: &Cell) -> String {
    let text = cell.text();
    if text.contains(['"', '\'', ',', '\r', '\n']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text
    }
}

fn line(cells: &[Cell]) -> String {
    cells.iter().map(field).collect::<Vec<_>>().join(",")
}

/// A list as CSV text: the headings first, then one line per row. A field that holds a comma, a
/// quote or a line break is quoted, and a quote inside it is doubled, so a spreadsheet reads the
/// cells back as they were written. Lines end with `\r\n`, and the last has no terminator.
///
/// ```
/// use domain_finance::accounting::{csv_of, Cell};
///
/// let rows = vec![vec![Cell::Text("a,b".into()), Cell::Number(1.5), Cell::Empty(())]];
/// assert_eq!(csv_of(&["x".to_owned(), "y".to_owned(), "z".to_owned()], &rows), "x,y,z\r\n\"a,b\",1.5,");
/// ```
#[must_use]
pub fn csv_of(headings: &[String], rows: &[Vec<Cell>]) -> String {
    let head: Vec<Cell> = headings.iter().cloned().map(Cell::Text).collect();
    std::iter::once(line(&head))
        .chain(rows.iter().map(|row| line(row)))
        .collect::<Vec<_>>()
        .join("\r\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_commas_and_breaks_are_quoted_and_quotes_doubled() {
        let cell = |t: &str| Cell::Text(t.to_owned());
        assert_eq!(field(&cell("plain")), "plain");
        assert_eq!(field(&cell("a\"b")), "\"a\"\"b\"");
        assert_eq!(field(&cell("it's")), "\"it's\"");
        assert_eq!(field(&cell("a\nb")), "\"a\nb\"");
        assert_eq!(field(&Cell::Number(1500.0)), "1500");
        assert_eq!(field(&Cell::Number(0.1)), "0.1");
    }
}
