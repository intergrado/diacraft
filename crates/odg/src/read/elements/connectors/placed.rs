//! **How the standard glue points of a shape whose element says no flips or no turn of its own are named** (under the bullet on flips, item 6, and its bullet on objects written again, item 7): by the place the point has.

use std::f64::consts::{FRAC_PI_4, TAU};

use crate::read::glue_row_beside;
use crate::write::elements::own::wrap_turn;

/// How far past half way between two quarter turns a turn may be and still count as the one below it (radians): the copies of a drawing hold an angle at nine places, and a member's turn is a sum of
/// such angles.
const HALF_WAY: f64 = 1e-8;

/// **How the standard glue points of a shape whose element says no flips or no turn of its own are named** (under the bullet on flips, item 6, and its
/// bullet on objects written again, item 7): by the place the point has. `beside` is [`glue_row_beside`]'s flag for the element as it is written, `across` the flips of the model's rows against the
/// element's own, and `quarters` the quarter turns counterclockwise ([`quarter_turns`]) the rows take after them that the element does not say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Placed {
    pub beside: bool,
    pub across: (bool, bool),
    pub quarters: u32,
}

impl Placed {
    /// The glue id of the standard row `row`.
    pub(crate) fn id(self, row: u32) -> u32 {
        glue_row_beside(turned_row(mirrored_row(row, self.across), self.quarters % 4), self.beside)
    }

    /// The row the glue id `id` of a standard point names: [`Placed::id`]'s inverse.
    pub(crate) fn row(self, id: u32) -> u32 {
        mirrored_row(turned_row(glue_row_beside(id, self.beside), 4 - self.quarters % 4), self.across)
    }

    /// Whether the points are named as the element's markup alone names them.
    pub(crate) fn is_by_the_markup(self) -> bool {
        self.across == (false, false) && self.quarters.is_multiple_of(4)
    }
}

/// A row mirrored across its shape's frame along each axis of `across` (x, y): of the four standard rows, 1 and 3 change places across x and 0 and 2 across y. Any other row stays.
pub(crate) fn mirrored_row(row: u32, (x, y): (bool, bool)) -> u32 {
    match row {
        1 if x => 3,
        3 if x => 1,
        0 if y => 2,
        2 if y => 0,
        n => n,
    }
}

/// The standard row at the place that `quarters` quarter turns counterclockwise (0 to 4) take the row `row` to: the four are the top, the left, the bottom and the right, each a quarter turn after
/// the one before. Any other row stays.
fn turned_row(row: u32, quarters: u32) -> u32 {
    if row < 4 { (row + quarters.min(4)) % 4 } else { row }
}

/// **The quarter turns, 0 to 3, that the turn `angle` counts as** (radians, counterclockwise): the nearest, and half way between two the one below it, counted counterclockwise from 0 (45 degrees
/// count as 0, 135 as 1, 225 as 2 and 315 as 3). A turn that is no number is none.
pub(crate) fn quarter_turns(angle: f64) -> u32 {
    let turn = wrap_turn(angle);
    let from_zero = if turn < 0.0 { turn + TAU } else { turn };
    let passed = [1.0, 3.0, 5.0, 7.0].into_iter().map(|eighths| u32::from(from_zero > eighths * FRAC_PI_4 + HALF_WAY));
    passed.sum::<u32>() % 4
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/elements/connectors/placed/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/odg/src/read/elements/connectors/placed/kani_proofs.rs"]
mod kani_proofs;
