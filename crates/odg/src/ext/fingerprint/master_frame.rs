//! The stamp of the formulas that the frame of a master's shape has (item 4): what an item that says "the formulas of the frame are the master's" is held to, so that a
//! master edited since is told.
//!
//! The digest is fed, for each cell of the frame that holds a formula of more than a number, in the order of [`FrameCell::ALL`], its name and the text of its formula. A value and a unit are no part
//! of it: an instance has its own.

use diacraft_doc::{FormulaSlot, Shape};

use super::{Digest, Fp};
use crate::ext::frame_as_master::{FrameCell, is_a_formula};

/// What the digest is of.
const DOMAIN: &str = "master-frame";

/// The stamp of the formulas of the frame of a master's shape.
pub(crate) fn master_frame_fp(shape: &Shape) -> Fp {
    let mut digest = Digest::new(DOMAIN);
    for cell in FrameCell::ALL {
        if let Some(FormulaSlot::Local(formula)) = shape.sheet.cells.get(cell.name()).filter(|held| is_a_formula(held)).map(|held| &held.formula) {
            digest.text(cell.name()).text(&formula.source);
        }
    }
    digest.finish()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/fingerprint/master_frame/tests.rs"]
mod tests;
