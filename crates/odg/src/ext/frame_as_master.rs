//! **A shape of a master says that the formulas of its frame are the master's**, the value of the attribute `frame-as-master`: the version of the form, the stamp of the
//! formulas that the frame of the master's shape has, and a token with the value of each cell of the shape's frame that has its formula from there.
//!
//! `1 m.<stamp> c.PinX=1.7 c.PinY=0.7 c.Width=0.2 c.Height=0.2`: four cells of the shape inherit, each with its value. The reader judges the shape by these values as by those of cells that carry the
//! formulas, and gives it cells with no formula of their own, so that a drawing of thousands of instances holds the formulas once, in the master.
//!
//! **One text for one value**: two spaces, a name twice or out of its order, an empty value and an escape that no byte needs are none of the form.

mod cell_fate;
mod frame_cell;
mod held_cell;
mod last_slot;
mod named_cells;
mod settled;

pub(crate) use cell_fate::CellFate;
pub(crate) use frame_cell::{FrameCell, is_a_formula};
pub(crate) use held_cell::HeldCell;
pub(crate) use last_slot::LastSlot;
pub(crate) use named_cells::NamedCells;
pub(crate) use settled::settle;

use crate::error::OdgError;
use crate::ext::fingerprint::Fp;
use crate::ext::payload::MOST_ITEM_BYTES;
use crate::read::Reader;

/// The version of the form, its first token.
const VERSION: &str = "1";

/// What stands in front of the stamp of the formulas of the master shape's frame.
const STAMP: &str = "m.";

/// Which cells of a shape's frame have their formulas from its master's shape, with their values.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FrameAsMaster {
    /// The stamp that the formulas of the master shape's frame had (`fingerprint::master_frame_fp`).
    pub stamp: Fp,
    /// One or more, in the order of [`FrameCell::ALL`], each name once.
    pub cells: Vec<HeldCell>,
}

impl FrameAsMaster {
    /// The value of the attribute, or `None` for what the form has no text for: no cell, or an empty text as a value.
    pub(crate) fn text(&self) -> Option<String> {
        if self.cells.is_empty() {
            return None;
        }
        let mut out = format!("{VERSION} {STAMP}{}", self.stamp.text());
        for held in &self.cells {
            out.push(' ');
            held.write(&mut out)?;
        }
        Some(out)
    }

    /// The item a value says, or `None` for a value that is not one of this form: another version, no cell, a token that says no cell of a frame, or names that do not rise.
    pub(crate) fn parse(value: &str) -> Option<FrameAsMaster> {
        let mut tokens = value.split(' ');
        if tokens.next()? != VERSION {
            return None;
        }
        let stamp = Fp::parse(tokens.next()?.strip_prefix(STAMP)?)?;
        let mut named = NamedCells::default();
        let mut cells: Vec<HeldCell> = Vec::new();
        for token in tokens {
            let held = HeldCell::parse(token)?;
            // The names rise, so there are no more of them than a frame has cells.
            named = named.then(held.cell)?;
            cells.push(held);
        }
        if cells.is_empty() { None } else { Some(FrameAsMaster { stamp, cells }) }
    }

    /// The cells that the item names.
    pub(crate) fn named(&self) -> NamedCells {
        self.cells.iter().fold(NamedCells::default(), |named, held| named.then(held.cell).unwrap_or(named))
    }

    /// The value that the item gives a cell, where it names the cell and says one.
    pub(crate) fn value(&self, cell: FrameCell) -> Option<&str> {
        self.cells.iter().find(|held| held.cell == cell)?.value.as_deref()
    }
}

/// The item the attribute's value says, its bytes charged first. A value that does not read, or one past [`MOST_ITEM_BYTES`], is left out with a warning.
pub(crate) fn read(r: &mut Reader<'_>, value: &str) -> Result<Option<FrameAsMaster>, OdgError> {
    let mut item = None;
    if value.len() <= MOST_ITEM_BYTES {
        r.take_bytes(value.len())?;
        item = FrameAsMaster::parse(value);
    }
    if item.is_none() {
        unreadable(r);
    }
    Ok(item)
}

/// Says that an item does not read, or does not fit the master it names, and is left out.
pub(crate) fn unreadable(r: &mut Reader<'_>) {
    r.warn("diacraft_tier2_unreadable", || {
        "what a shape's DiaCraft data says of the formulas of its master's frame does not read, and is left out".to_owned()
    });
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/ext/frame_as_master/tests.rs"]
mod tests;
