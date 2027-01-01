//! The drawing of the Hand-Drawn button: a square whose outline is drawn twice, a little off, as a pen does.

use super::{P, Pen};

/// The first pass of the pen, round the square and on past where it began.
const FIRST: [P; 10] =
    [(0.1, 0.18), (0.5, 0.12), (0.86, 0.15), (0.83, 0.5), (0.86, 0.84), (0.48, 0.87), (0.15, 0.83), (0.17, 0.5), (0.13, 0.16), (0.34, 0.11)];

/// The second pass: the same square, a little to the side of the first at every corner.
const SECOND: [P; 9] = [(0.19, 0.09), (0.56, 0.17), (0.92, 0.1), (0.9, 0.46), (0.93, 0.9), (0.54, 0.82), (0.08, 0.9), (0.11, 0.54), (0.19, 0.09)];

/// Draws the two passes, the first in ink and the second in the accent.
pub(super) fn draw(pen: &Pen<'_>) {
    pen.path(&FIRST);
    pen.acc_path(&SECOND);
}
