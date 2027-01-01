//! Where the pin of a text block stands in the block as the block is laid out, on a mirrored shape.
//!
//! A mirrored shape has its whole text block mirrored with it, and the letters are then written from left to right in the mirrored block: the block lies in
//! the shape's frame where it would lie with no flip, and the mirror of the shape carries it to the other side. So on each axis that an odd number of flips
//! mirrors, the shape's own and its groups' counted together, the block is laid out by the pin's distance from the other edge. The cells stay as they are.

/// The place along one side of a text block of `size` of the block's own pin `pin` (`TxtLocPinX` of `TxtWidth`, or `TxtLocPinY` of `TxtHeight`) as the block is
/// laid out: `size - pin` on a mirrored axis, else `pin`. A pin at the middle is the same either way.
pub fn laid_local_pin(pin: f64, size: f64, mirrored: bool) -> f64 {
    if mirrored { size - pin } else { pin }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/doc/src/block_pin/tests.rs"]
mod tests;
