//! What the group of a table says of it: its tracks as read, and the stamps of its members.

use super::MOST_TRACKS;
use crate::held::odf::{Held, HeldGroup, OdfShape};
use crate::held::stamp::Stamp;
use crate::sheet::raw::{Passthrough, RawAttrs};

/// The attribute that tells the first held value of a table's group, the one with the tracks, from the second.
const ROWS: &str = "rows";

/// The attribute of the first held value with the growth of the rows.
const GROWTH: &str = "row-growth";

/// The attribute of the first held value with the shares of the columns that state no width.
const OPEN_COLUMNS: &str = "open-columns";

/// The attribute of the first held value that says a row states no height.
const OPEN_ROWS: &str = "open-rows";

/// The mark of the group that stands for a table.
///
/// **The stamps say whether the members are still the table's.** The first is over the places and looks of all members ([`looks_stamp`](super::looks_stamp)): when it is wrong, the cells win and the group is an
/// ordinary group. The second is over the words of the cells that are not marked as changed ([`words_stamp`](super::words_stamp)): when it is wrong, another program changed words.
#[derive(Clone, Debug, PartialEq)]
pub struct TableMark {
    /// The number of rows.
    pub rows: u32,
    /// The number of columns.
    pub columns: u32,
    /// The widths of the columns as read, in inches.
    pub column_widths: Vec<f64>,
    /// The heights of the rows in inches as read, or after a new size the heights that the new size started from.
    pub row_heights: Vec<f64>,
    /// How much words made each row taller than the table had it, as a share of the table's height; empty when no row grew, and after a new size.
    pub row_growth: Vec<f64>,
    /// For each column that states no width in the file, its share of what the others leave of the frame's width, and `None` for one that states its width; empty when every column does.
    pub open_columns: Vec<Option<u32>>,
    /// Whether a row of the file states no height, so that opening works it out from the frame's height.
    pub open_rows: bool,
    /// The stamp of the places and looks of all members.
    pub looks: Stamp,
    /// The stamp of the words of the cells.
    pub words: Stamp,
}

impl TableMark {
    /// The two held values that say the mark.
    pub fn held(&self) -> [Held; 2] {
        let mut attrs = RawAttrs::from_pairs([
            (ROWS, self.rows.to_string()),
            ("columns", self.columns.to_string()),
            ("column-widths", numbers_text(&self.column_widths)),
            ("row-heights", numbers_text(&self.row_heights)),
        ]);
        if !self.row_growth.is_empty() {
            attrs.push(GROWTH, &numbers_text(&self.row_growth));
        }
        if !self.open_columns.is_empty() {
            attrs.push(OPEN_COLUMNS, &shares_text(&self.open_columns));
        }
        if self.open_rows {
            attrs.push(OPEN_ROWS, "1");
        }
        [value(self.looks, attrs), value(self.words, RawAttrs::new())]
    }

    /// The mark that `odf` holds, when it holds one that reads: the tracks and both stamps.
    pub fn of(odf: &OdfShape) -> Option<TableMark> {
        let mut values = odf.held.iter().filter(|held| held.group == HeldGroup::Table);
        let tracks = values.clone().find(|held| held.attrs.get(ROWS).is_some())?;
        let words = values.find(|held| held.attrs.is_empty())?;
        let mark = TableMark {
            rows: tracks.attrs.get(ROWS)?.parse().ok()?,
            columns: tracks.attrs.get("columns")?.parse().ok()?,
            column_widths: numbers_of(tracks.attrs.get("column-widths")?)?,
            row_heights: numbers_of(tracks.attrs.get("row-heights")?)?,
            row_growth: match tracks.attrs.get(GROWTH) {
                Some(text) => numbers_of(text)?,
                None => Vec::new(),
            },
            open_columns: match tracks.attrs.get(OPEN_COLUMNS) {
                Some(text) => shares_of(text)?,
                None => Vec::new(),
            },
            open_rows: tracks.attrs.get(OPEN_ROWS).is_some(),
            looks: tracks.stamp?,
            words: words.stamp?,
        };
        let fits = |count: u32, tracks: &[f64]| usize::try_from(count).is_ok_and(|count| count == tracks.len() && count > 0);
        let grown = mark.row_growth.is_empty() || fits(mark.rows, &mark.row_growth);
        let open = mark.open_columns.is_empty() || usize::try_from(mark.columns).is_ok_and(|count| count == mark.open_columns.len());
        (grown && open && fits(mark.columns, &mark.column_widths) && fits(mark.rows, &mark.row_heights)).then_some(mark)
    }
}

/// One held value of a table, stamped.
fn value(stamp: Stamp, attrs: RawAttrs) -> Held {
    Held { group: HeldGroup::Table, stamp: Some(stamp), attrs, kept: Passthrough::new() }
}

/// The shares, apart by one space, `-` for a column that states its width.
fn shares_text(shares: &[Option<u32>]) -> String {
    shares.iter().map(|share| share.map_or_else(|| "-".to_owned(), |share| share.to_string())).collect::<Vec<_>>().join(" ")
}

/// The shares of such a text: `None` when a word is neither `-` nor a share, or there are too many.
fn shares_of(text: &str) -> Option<Vec<Option<u32>>> {
    let mut shares = Vec::new();
    for word in text.split(' ') {
        if shares.len() >= MOST_TRACKS {
            return None;
        }
        shares.push(if word == "-" { None } else { Some(word.parse().ok()?) });
    }
    Some(shares)
}

/// The numbers, each as the shortest text that reads back as it, apart by one space.
fn numbers_text(numbers: &[f64]) -> String {
    numbers.iter().map(f64::to_string).collect::<Vec<_>>().join(" ")
}

/// The numbers of such a text: `None` when one is no finite number of 0 or more, or there are too many.
fn numbers_of(text: &str) -> Option<Vec<f64>> {
    let mut numbers = Vec::new();
    for word in text.split(' ') {
        let n: f64 = word.parse().ok().filter(|n: &f64| n.is_finite() && *n >= 0.0)?;
        if numbers.len() >= MOST_TRACKS {
            return None;
        }
        numbers.push(n);
    }
    Some(numbers)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/doc/src/held/odf/table/table_mark/tests.rs"]
mod tests;
