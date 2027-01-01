//! The leader of an ordinate and the side of it that the number stands on (S-R15; our own drawing by M18).
//!
//! A leader stands at the point that it measures to, square to the dimension. It begins at the height of the number and goes to 4 pt under a point that is higher and to 4 pt over any other, and **no
//! line leads to the begin**. The number stands on the page to the left of the leader of a higher point and to the right of any other. That holds however near the point is: beside the height of the
//! number a leader is short, or turns back on itself, and none is left out. No formula divides.

use super::dim_figures::stroke;
use crate::stencil::family_general::figure::Path;

/// How far short of its point a leader stops, in millimetres: 4 pt.
pub(super) const SHORT: f64 = 4.0 / 72.0 * 25.4;

/// Whether a point at the height `point` is higher than the numbers, which stand at `level`; both are formulas. What rounding leaves of two equal heights, a millionth of an inch at most, is none.
fn is_higher(point: &str, level: &str) -> String {
    format!("{point}-{level}>0.000001")
}

/// The leader through the places `from`, the number first, on to the point (`along`, `point`), which it stops `short` of; `level` is the height of the number. `short` is the formula of [`SHORT`].
pub(super) fn leader(from: &[(&str, &str)], [along, point]: [&str; 2], level: &str, short: &str) -> Path {
    let stop = format!("{point}+IF({},-1,1)*{short}", is_higher(point, level));
    let mut places = from.to_vec();
    places.push((along, &stop));
    stroke(&places)
}

/// Where in its block, `wide` across, the pin of a number is, which stands on the leader: at its left edge or its right one. A mirrored dimension has the right of the page on its other side. `of` is the
/// way from the shape that holds the number to the dimension, empty on the dimension itself; `point` and `level` are formulas of the holder.
pub(super) fn edge_at_the_leader(of: &str, wide: &str, point: &str, level: &str) -> String {
    let higher = is_higher(point, level);
    format!("IF({of}FlipX,IF({higher},0,{wide}),IF({higher},{wide},0))")
}
