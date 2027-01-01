//! Where the text block of a shape lies in the shape's frame.

use diacraft_doc::SheetRef;
use diacraft_doc::block_pin::laid_local_pin;

use crate::draw::read::{Pose, Reader};
use crate::draw::route::P;
use crate::draw::text_block::block_number;

/// The cells that say where a block lies in its shape's frame, but for its angle.
pub(super) struct Block {
    pub(super) size: P,
    pin: P,
    pub(super) own_pin: P,
    /// The flips of the shape and of its groups together, across and up.
    flips: (bool, bool),
}

impl Block {
    /// The block of `sheet`, a shape whose pose is `pose` and whose groups have the flips `groups`.
    pub(super) fn read(reader: &Reader<'_>, sheet: &SheetRef, pose: &Pose, groups: (bool, bool)) -> Block {
        let pair = |across, up| (block_number(reader, sheet, across), block_number(reader, sheet, up));
        Block {
            size: pair("TxtWidth", "TxtHeight"),
            pin: pair("TxtPinX", "TxtPinY"),
            own_pin: pair("TxtLocPinX", "TxtLocPinY"),
            flips: (pose.flip_x != groups.0, pose.flip_y != groups.1),
        }
    }

    /// Where the middle of the block is in the shape's frame when it hangs by `own_pin` and is turned by `angle`.
    pub(super) fn middle(&self, own_pin: P, angle: f64) -> P {
        let (flip_x, flip_y) = self.flips;
        let loc = (laid_local_pin(own_pin.0, self.size.0, flip_x), laid_local_pin(own_pin.1, self.size.1, flip_y));
        Pose { pin: self.pin, loc, angle, flip_x, flip_y }.up((self.size.0 * 0.5, self.size.1 * 0.5))
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/connect/reverse/own_words/block/tests.rs"]
mod tests;
