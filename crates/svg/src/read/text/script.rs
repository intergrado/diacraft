//! Whether a run is a raised or a lowered one: small beside the text round it, and a little off its line.

use std::ops::RangeInclusive;

/// The `Pos` cell of a superscript.
const RAISED: u8 = 1;
/// The `Pos` cell of a subscript.
const LOWERED: u8 = 2;
/// The size of raised and lowered letters, in sizes of the text round them: the program's own.
pub(super) const DRAWN_SIZE: f64 = 0.65;
/// How large a run may be beside the text round it to be one.
const SIZES: RangeInclusive<f64> = 0.5..=0.8;
/// How far below the line a lowered run stands, in sizes of the text round it (the program's own stands 0.14 below).
const BELOW: RangeInclusive<f64> = 0.05..=0.35;
/// How far above it a raised run stands (the program's own stands 0.45 above).
const ABOVE: RangeInclusive<f64> = 0.2..=0.65;
/// Rounding in the ranges' ends.
const SLACK: f64 = 1.0e-9;

/// The `Pos` of a run of `size` that stands `below` (negative: above) a line of text of size `around`: 0 for one that is neither.
pub(super) fn position(size: f64, around: f64, below: f64) -> u8 {
    let within = |range: &RangeInclusive<f64>, n: f64| n >= range.start() - SLACK && n <= range.end() + SLACK;
    if !within(&SIZES, size / around) {
        return 0;
    }
    let down = below / around;
    if within(&BELOW, down) {
        LOWERED
    } else if within(&ABOVE, -down) {
        RAISED
    } else {
        0
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/svg/src/read/text/script/tests.rs"]
mod tests;
