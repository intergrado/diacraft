//! A row of the table.

use std::collections::HashMap;

use super::Test;
use super::kept::{is_kept_value, keys_kept_of};
use super::{BLOCK_ARROWS, TURNS, Table, arrow_values_of, clauses, default_of, table, value_in};
use crate::model::figures::outlines::Family;
use crate::style::Corners;

/// The condition of a row that has none: the shape is not turned inside its box (item 3).
const UNTURNED: &str = "direction=east";

/// What a save writes for a key that a condition asks to be above zero and that draw.io gives 0: the notch of the notched arrow and of the chevron.
const WRITTEN_ABOVE_ZERO: &str = "15";

/// What a row of the table draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// An instance of one of DiaCraft's built-in masters.
    Master,
    /// One of the outlines M-GEO builds, as the shape's own `Geometry`.
    Figure,
}

/// A row of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    /// The draw.io name: a `shape` value, or `shape|icon`.
    pub key: &'static str,
    /// The id of the master, or the name of the figure.
    pub target: &'static str,
    /// What the row draws.
    pub kind: Kind,
    /// The condition the style's values must meet, as the table writes it; `None` for a row of a name that needs none.
    pub when: Option<&'static str>,
}

impl Row {
    /// Whether the open turns the master of this row by the cell's `direction`: its condition is `turns`.
    pub fn turns(&self) -> bool {
        self.when == Some(TURNS)
    }

    /// Whether the row is for one of the outlines draw.io draws itself, a `figure` of its own name: the reader draws that outline for the name whatever else the cell is.
    pub fn is_own_outline(&self) -> bool {
        self.kind == Kind::Figure && self.key == self.target
    }

    /// Whether the corners of the outline this row draws are rounded by the shape's `Rounding`, as draw.io rounds a polygon's by `rounded` and `arcSize`. A `folder`, a `callout` and a
    /// `umlLifeline` are not: draw.io rounds the body of the first alone, leaves the tip of the second, and rounds the last by its head's sides, which their rows do. `false` for a
    /// master's row.
    pub fn takes_rounding(&self) -> bool {
        self.kind == Kind::Figure && Family::of(Some(self.target)).corners().is_some()
    }

    /// Whether the corners of the outline this row draws are rounded as a box's: `arcSize` is then a share of the shorter side, unless `absoluteArcSize=1` stands beside it (S-R19).
    /// `false` for a master's row.
    pub fn rounds_as_box(&self) -> bool {
        self.kind == Kind::Figure && Family::of(Some(self.target)).corners() == Some(Corners::Box)
    }

    /// The condition the row is chosen by: its own, or that the shape is not turned.
    pub(super) fn condition(&self) -> &'static str {
        self.when.unwrap_or(UNTURNED)
    }

    /// Whether the words of `kept`, the text of a [`VALUES_ROW`](crate::model::figures::library::VALUES_ROW), meet the row's condition: of the rows of one name that draw the same
    /// master, the one that the file's words chose.
    pub fn is_met_by(&self, kept: &str) -> bool {
        meets_all(&clauses(self.condition()).unwrap_or_default(), kept)
    }

    /// The style keys a save writes beside the name, so that draw.io draws the shape as the row's master shows it and the file reads back as this row: each key of the condition that
    /// draw.io's own value does not meet, with a value that does. [`Row::written_from`] puts the file's own words in their places, and after them.
    pub fn written(&self) -> Vec<(&'static str, &'static str)> {
        let all = clauses(self.condition()).unwrap_or_default();
        all.into_iter()
            .filter(|(name, test)| !test.meets(default_of(name)))
            .filter_map(|(name, test)| {
                let value = match test {
                    Test::AboveZero => WRITTEN_ABOVE_ZERO,
                    Test::Zero => "0",
                    Test::OneOf(words) => words.split('|').next()?,
                    Test::EndsWith(end) => written_ending(end),
                    // Draw.io's own value is none: there is nothing to write.
                    Test::Absent => return None,
                };
                Some((name, value))
            })
            .collect()
    }

    /// [`Row::written`], with the file's own word for each key that `kept` holds and still meets the row with, and then the other words that `kept` holds (the event's `symbol`, the task's
    /// `taskMarker`, the gateway's `gwType`, the shaft of a block arrow), while the row is still the one those words choose: a shape changed to another master of the same name writes none of
    /// the old one's. `kept` is the text of a [`VALUES_ROW`](crate::model::figures::library::VALUES_ROW), or of an [`ARROW_VALUES_ROW`](crate::model::figures::library::ARROW_VALUES_ROW) for a block
    /// arrow; a drawing's file holds it, so it is checked.
    pub fn written_from(&self, kept: Option<&str>) -> Vec<(&'static str, String)> {
        let asked = clauses(self.condition()).unwrap_or_default();
        let said = kept.map(|kept| said_by(self.key, kept)).unwrap_or_default();
        let mut written: Vec<(&'static str, String)> = self
            .written()
            .into_iter()
            .map(|(name, instead)| {
                let own = said
                    .iter()
                    .find(|(key, _)| *key == name)
                    .map(|(_, own)| *own)
                    .filter(|own| asked.iter().any(|(key, test)| *key == name && test.meets(own)));
                (name, own.unwrap_or(instead).to_owned())
            })
            .collect();
        if kept.is_some_and(|kept| meets_all(&asked, kept)) {
            for (name, value) in said {
                if !written.iter().any(|(key, _)| *key == name) {
                    written.push((name, value.to_owned()));
                }
            }
        }
        written
    }
}

/// The keys and values of `kept`, the text of a [`VALUES_ROW`](crate::model::figures::library::VALUES_ROW), that may be written into the style of a shape named `shape`. A drawing's file holds the text, so each is checked
/// again, and nothing but the library's keys with such values comes out of it.
pub fn values_of<'k>(shape: &str, kept: &'k str) -> impl Iterator<Item = (&'static str, &'k str)> + use<'k> {
    keys_kept_of(shape).filter_map(move |key| {
        let value = value_in(kept, key)?;
        is_kept_value(key, value).then_some((key, value))
    })
}

/// What `kept` says of the style of a shape named `shape`: the values that [`values_of`] gives, and of a block arrow, whose row is another, those of [`arrow_values_of`].
fn said_by<'k>(shape: &str, kept: &'k str) -> Vec<(&'static str, &'k str)> {
    if shape.starts_with(BLOCK_ARROWS) { arrow_values_of(kept).collect() } else { values_of(shape, kept).collect() }
}

/// Whether the words of `kept` meet every clause of `asked`, read as the words of the style that they were taken from: a `none` stands for no value, but for `outline`, whose `none` is a
/// word of its own.
fn meets_all(asked: &[(&'static str, Test)], kept: &str) -> bool {
    asked.iter().all(|(name, test)| {
        let own = value_in(kept, name).filter(|value| *value != "none" || *name == "outline");
        test.meets(own.unwrap_or_else(|| default_of(name)))
    })
}

/// What a save writes for a key a condition asks to end so, when the shape kept no value of its own: for the symbol of the older gateway form, the exclusive gateway, BPMN's plain one.
fn written_ending(end: &'static str) -> &'static str {
    if end == "Gw" { "exclusiveGw" } else { end }
}

pub(super) fn parse(text: &'static str) -> Table {
    let mut rows: Vec<Row> = Vec::new();
    let mut by_key: HashMap<&'static str, Vec<usize>> = HashMap::new();
    // The first line is the header.
    for line in text.lines().skip(1) {
        let mut columns = line.split('\t');
        let (Some(key), Some(target), Some(kind)) = (columns.next(), columns.next(), columns.next()) else { continue };
        let kind = match kind.trim() {
            "master" => Kind::Master,
            "figure" => Kind::Figure,
            _ => continue,
        };
        let when = columns.next().map(str::trim).filter(|c| !c.is_empty());
        if key.is_empty() || target.is_empty() || when.is_some_and(|c| clauses(c).is_none()) {
            continue;
        }
        let of_key = by_key.entry(key).or_default();
        if of_key.iter().any(|at| rows.get(*at).is_some_and(|row| row.when.is_none() || row.turns())) {
            continue;
        }
        of_key.push(rows.len());
        rows.push(Row { key, target, kind, when });
    }
    Table { rows, by_key }
}

/// Every row of the table, in the file's order.
pub fn rows() -> &'static [Row] {
    &table().rows
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/mxfile/src/model/figures/library/row/tests.rs"]
mod tests;
