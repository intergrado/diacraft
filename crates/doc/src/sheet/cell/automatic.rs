//! The mark of an automatic colour: the letters of a run that an OpenDocument drawing gives no colour are black or white by what they stand on, which is worked out when they are
//! drawn. Their `Color` holds 0, black, and an attribute of DiaCraft's own beside it. The attribute is no part of the value or the formula, it goes where the cell goes, and whatever writes the cell
//! ends it. A `.diacraft` file keeps it as it keeps every attribute; the writer of a `.vsdx` leaves it out.

use std::sync::LazyLock;

use super::{Cell, FormulaSlot};
use crate::sheet::raw::RawAttrs;

/// The attribute that marks a colour as automatic.
pub const AUTOMATIC_COLOUR: &str = "DiaCraftAutomaticColor";

/// The attributes of every cell so marked: one list that they share.
static MARK: LazyLock<RawAttrs> = LazyLock::new(|| RawAttrs::from_pairs([(AUTOMATIC_COLOUR, "1")]));

impl Cell {
    /// The `Color` of letters whose colour is automatic: 0 with the mark.
    #[must_use]
    pub fn automatic_colour() -> Cell {
        Cell { raw: MARK.clone(), ..Cell::text_constant("0") }
    }

    /// Whether the cell is an automatic colour: it has the mark, and still the 0 it was marked with and no formula of its own.
    #[must_use]
    pub fn is_automatic_colour(&self) -> bool {
        !self.raw.is_empty()
            && self.raw.get(AUTOMATIC_COLOUR).is_some()
            && matches!(self.formula, FormulaSlot::Absent | FormulaSlot::Inherit)
            && self.value.as_ref().is_some_and(|value| value.text() == "0")
    }

    /// What the cell shows, as a cell of its own with no formula: its value alone, or the automatic colour. `None` for a cell with no value.
    #[must_use]
    pub fn as_shown(&self) -> Option<Cell> {
        if self.is_automatic_colour() { Some(Cell::automatic_colour()) } else { self.value.clone().map(Cell::constant) }
    }

    /// What tells an automatic colour from a black of the same value where a cell is made into a key or a stamp: nothing for every other cell.
    #[must_use]
    pub fn sign(&self) -> &'static str {
        if self.is_automatic_colour() { "~" } else { "" }
    }

    /// Whether the cell carries an attribute beside its value, its formula and its unit: the mark of an automatic colour is none.
    #[must_use]
    pub fn carries_attributes(&self) -> bool {
        !self.raw.is_empty() && !(self.raw.len() == 1 && self.is_automatic_colour())
    }

    /// Takes off what no write to the cell leaves on it: the error that it showed and the mark of an automatic colour.
    pub fn begin_write(&mut self) {
        self.error = None;
        self.end_automatic_colour();
    }

    /// Takes the mark off, as a write to the cell does. The cell's other attributes stay.
    pub fn end_automatic_colour(&mut self) {
        if self.raw.get(AUTOMATIC_COLOUR).is_some() {
            self.raw = RawAttrs::from_pairs(self.raw.iter().filter(|(name, _)| *name != AUTOMATIC_COLOUR));
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/doc/src/sheet/cell/automatic/tests.rs"]
mod tests;
