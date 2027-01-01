//! The matrices of a turn: made of its angles, joined with the view, and split into what `craft-effects` turns and projects by.

use super::{NO_TURN, shear_of};
use crate::painting::effects::vector::{cross, dot};

pub(super) fn identity() -> [[f64; 3]; 3] {
    [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
}

pub(super) fn product(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let column = |j: usize| [b[0][j], b[1][j], b[2][j]];
    a.map(|row| [dot(row, column(0)), dot(row, column(1)), dot(row, column(2))])
}

/// The rows of `m` as columns: the way back of a turn.
pub(super) fn transposed(m: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    [0, 1, 2].map(|i| [0, 1, 2].map(|j| m[j][i]))
}

/// The turn, radians: `x` about the vertical axis, then `y` about the horizontal, then `z` about the view. A positive `x` brings the
/// right side toward the viewer, a positive `y` the top, and a positive `z` turns counterclockwise as seen (x right, y up, z toward the viewer).
pub(super) fn rotation(x: f64, y: f64, z: f64) -> [[f64; 3]; 3] {
    let ((sx, cx), (sy, cy), (sz, cz)) = (x.sin_cos(), y.sin_cos(), z.sin_cos());
    let about_vertical = [[cx, 0.0, -sx], [0.0, 1.0, 0.0], [sx, 0.0, cx]];
    let about_horizontal = [[1.0, 0.0, 0.0], [0.0, cy, -sy], [0.0, sy, cy]];
    let about_view = [[cz, -sz, 0.0], [sz, cz, 0.0], [0.0, 0.0, 1.0]];
    product(&about_view, &product(&about_horizontal, &about_vertical))
}

/// The turn and then the view: straight along the view (`RotationType` 1), or oblique with the depth shown toward `corner` at 45 degrees
/// and half length along the diagonal (3 to 6: the top left, top right, bottom left or bottom right corner).
pub(super) fn view_of(turn: &[[f64; 3]; 3], corner: Option<(f64, f64)>) -> [[f64; 3]; 2] {
    let (across, up) = shear_of(corner);
    // A point `z` in front of the shape's plane is seen `z` times these the other way: what is behind goes toward the corner.
    let view = [[1.0, 0.0, -across], [0.0, 1.0, -up]];
    view.map(|row| [0, 1, 2].map(|j| dot(row, [turn[0][j], turn[1][j], turn[2][j]])))
}

/// A view as a pure turn and a map of the picture plane: `m = map * the first two rows of turn`, the map lower triangular as
/// `[[map[0], 0], [map[1], map[2]]]` and the turn's third row toward the viewer. `craft-effects` turns about three axes in an order of its
/// own and projects straight along the view, so the turn the specification gives, with the oblique shear after it, is handed over as
/// such a pair: every straight projection is one, and it is exact.
pub(super) fn split(m: &[[f64; 3]; 2]) -> Option<([f64; 3], [[f64; 3]; 3])> {
    let [first, second] = *m;
    let a = dot(first, first).sqrt();
    if a.is_nan() || a <= NO_TURN {
        return None;
    }
    let one = first.map(|v| v / a);
    let b = dot(second, one);
    let rest = [0, 1, 2].map(|j| second[j] - b * one[j]);
    let c = dot(rest, rest).sqrt();
    if c.is_nan() || c <= NO_TURN {
        return None;
    }
    let two = rest.map(|v| v / c);
    Some(([a, b, c], [one, two, cross(one, two)]))
}

/// The three angles, in degrees, that `craft-effects` turns by to make `turn`: it works with y down, and turns about its horizontal axis,
/// then its vertical, then the view.
pub(super) fn crate_angles(turn: &[[f64; 3]; 3]) -> [f64; 3] {
    // The turn with the y axis the other way.
    let sign = [1.0, -1.0, 1.0];
    let r = [0, 1, 2].map(|i| [0, 1, 2].map(|j| sign[i] * sign[j] * turn[i][j]));
    // The turn is Rz(c) Ry(b) Rx(a). The last angle is taken first, and the other two from what is left when it is undone: that holds at a
    // right angle of `b` too, where `c` may be any angle and `a` follows it.
    let c = r[1][0].atan2(r[0][0]);
    let (sin, cos) = c.sin_cos();
    let b = (-r[2][0]).atan2(cos * r[0][0] + sin * r[1][0]);
    let a = (sin * r[0][2] - cos * r[1][2]).atan2(cos * r[1][1] - sin * r[0][1]);
    [a, b, c].map(f64::to_degrees)
}
