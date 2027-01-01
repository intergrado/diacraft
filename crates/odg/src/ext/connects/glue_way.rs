//! The direction of a connection point and the way a connector leaves it.
//!
//! An `.odg` file says the way out of a glue point. The cells `DirX` and `DirY` of an ordinary point say the opposite: they face into the shape. A drawing of DiaCraft 0.3.0 and before has cells
//! that face out of it, so the box of the shape says which of the two a point is, as the engine reads it (of `docs/commands/connectors.md`):
//!
//! * on the outline of the box the way out is the one of the direction and its opposite that goes out of the box;
//! * elsewhere, and in a box so thin that both go out of it, it is the one that reaches the outline sooner;
//! * the direction itself where neither is so: along a side, in the middle, beside the box, where neither way crosses it, and for a shape whose box has no area.

use diacraft_doc::{Sheet, Value};

use crate::write::elements::own;

/// How far from a side a point may stand and still be on it, inches.
const ON_SIDE: f64 = 1.0e-4;

/// Less than this of a direction's length, or of an area, is none.
const NONE: f64 = 1.0e-9;

/// Two ways out whose lengths differ by no more than this share of them are equally long.
const AS_LONG: f64 = 1.0e-6;

/// The four standard points of a shape as shares of its box, with the way out of each: the middles of the top, the left, the bottom and the right side.
pub(crate) const STANDARD: [(Pair, Pair); 4] =
    [((0.5, 1.0), (0.0, 1.0)), ((0.0, 0.5), (-1.0, 0.0)), ((0.5, 0.0), (0.0, -1.0)), ((1.0, 0.5), (1.0, 0.0))];

/// A place or a direction, x to the right and y up: inches in the shape's own frame.
pub(crate) type Pair = (f64, f64);

/// The way a connector leaves the point at `at` in a box of `size`, whose cells give the direction `cells`.
pub(crate) fn way_out(at: Pair, size: Pair, cells: Pair) -> Pair {
    if leaves_by_the_opposite(at, size, cells) { opposite(cells) } else { cells }
}

/// The direction the cells of the point at `at` in a box of `size` hold when a connector leaves it by `way`: the opposite, into the shape, where [`way_out`] reads that as `way`. It is `way` itself in
/// a place that tells no inside from an outside, and for a way out that goes through the shape.
pub(crate) fn cells_for(at: Pair, size: Pair, way: Pair) -> Pair {
    let inward = opposite(way);
    if leaves_by_the_opposite(at, size, inward) { inward } else { way }
}

/// Whether the first four rows of the `Connection` section of `sheet` face the way the reader makes the four standard rows of a shape of its size face; a row that says no direction does. The four of a
/// drawing of DiaCraft 0.3.0 and before face out of the shape.
pub(crate) fn face_as_read(sheet: &Sheet) -> bool {
    let side = |name: &str| own::cell_number(sheet, name).unwrap_or(0.0);
    face_as_read_in(sheet, (side("Width"), side("Height")))
}

/// The same of a shape that is read in a box of `size`: a line that is written as the outline it draws has no height of its own, and the outline's box has one.
pub(crate) fn face_as_read_in(sheet: &Sheet, size: Pair) -> bool {
    let rows = sheet.sections.iter().filter(|s| s.name.as_str() == "Connection").flat_map(|s| s.rows.iter());
    rows.zip(STANDARD).all(|(row, ((x, y), way))| {
        let (dx, dy) = cells_for((x * size.0, y * size.1), size, way);
        let says = |cell: &str, want: f64| row.cells.get(cell).is_none_or(|c| c.value.as_ref().and_then(Value::number) == Some(want));
        says("DirX", dx) && says("DirY", dy)
    })
}

/// `way` turned round, with no zero below 0.
fn opposite(way: Pair) -> Pair {
    (0.0 - way.0, 0.0 - way.1)
}

/// Whether the opposite of the direction `way` is the way out of the box at `at`.
fn leaves_by_the_opposite(at: Pair, (w, h): Pair, way: Pair) -> bool {
    let length = way.0.hypot(way.1);
    if !(length.is_finite() && length > NONE && at.0.is_finite() && at.1.is_finite() && w > 0.0 && h > 0.0 && (w * h).is_finite() && w * h > NONE) {
        return false;
    }
    // How far inside each side the point is, and how fast the direction nears it.
    let sides = [(at.0, -way.0), (w - at.0, way.0), (at.1, -way.1), (h - at.1, way.1)].map(|(inside, rate)| (inside, rate / length));
    let (mut far, mut goes_out) = ([f64::INFINITY; 2], [false; 2]);
    for (inside, rate) in sides.into_iter().filter(|(_, rate)| rate.abs() > NONE) {
        let which = usize::from(rate < 0.0);
        if let (Some(far), Some(out)) = (far.get_mut(which), goes_out.get_mut(which)) {
            *far = far.min(inside / rate.abs());
            *out |= inside.abs() <= ON_SIDE;
        }
    }
    let on_outline = sides.iter().all(|(inside, _)| *inside >= -ON_SIDE) && sides.iter().any(|(inside, _)| inside.abs() <= ON_SIDE);
    if on_outline && goes_out != [true, true] {
        return goes_out == [false, true];
    }
    let [along, against] = far;
    // Beside the box: the line through the point passes it.
    if along + against < 0.0 || sides.iter().any(|(inside, rate)| rate.abs() <= NONE && *inside < -ON_SIDE) {
        return false;
    }
    against < along - AS_LONG * (along.abs() + against.abs())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/connects/glue_way/tests.rs"]
mod tests;
