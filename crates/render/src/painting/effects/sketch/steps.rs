//! How many equal steps a side of a hand-drawn outline is cut into (Points). Its points are one
//! more than its steps: both its ends are points.

use kurbo::Vec2;

use super::side::Arc;

/// The fewest steps of a side.
const LEAST: usize = 3;
/// How near to a whole number, or to an angle in degrees, a value must be to count as that one: what the arithmetic is off by.
const NEAR: f64 = 1.0e-6;
/// The least and the most angle of an arc, in degrees, whose whole number counts as one less.
const ONE_LESS: (f64, f64) = (30.0, 180.0);

/// A straight side: one step more than `SketchAmount`.
pub(super) fn of_line(amount: u8) -> usize {
    (usize::from(amount) + 1).max(LEAST)
}

/// An arc of a circle or an ellipse: the left half of a circle counts its whole number as it stands.
pub(super) fn of_arc(amount: u8, arc: &Arc) -> usize {
    of_turn(amount, arc.sweep, middle_at(arc, 180.0, 180.0))
}

/// The corner that `Rounding` makes: the lower left quarter counts its whole number as it stands, and so do all the corners of a box whose
/// path goes counterclockwise from its lower left corner (`drawn`).
pub(super) fn of_corner(amount: u8, arc: &Arc, drawn: bool) -> usize {
    of_turn(amount, arc.sweep, drawn || middle_at(arc, 90.0, 225.0))
}

/// `floor((amount + 2) w / 90) - 1` for an arc that turns `w` degrees. Where the value before the floor is a whole number, it counts as one
/// less for an angle of 30 to 180 degrees, unless `whole` says it counts as it stands. A turn that is not a number counts as no turn.
pub(super) fn of_turn(amount: u8, sweep: f64, whole: bool) -> usize {
    // No arc turns more than once round, so the steps are bounded whatever the numbers of the row.
    let degrees = if sweep.is_finite() { sweep.abs().to_degrees().min(360.0) } else { 0.0 };
    let value = f64::from(u16::from(amount) + 2) * degrees / 90.0;
    let near = value.round();
    let counted = if (value - near).abs() >= NEAR {
        value.floor()
    } else if !whole && degrees > ONE_LESS.0 - NEAR && degrees < ONE_LESS.1 + NEAR {
        near - 1.0
    } else {
        near
    };
    // `counted` is from -1 to 108 for an amount of 25 and a full turn.
    (counted.max(0.0) as usize).saturating_sub(1).max(LEAST)
}

/// Whether `arc` turns `turn` degrees and its middle lies at `direction` degrees from its centre.
fn middle_at(arc: &Arc, turn: f64, direction: f64) -> bool {
    let (sin, cos) = (arc.start + arc.sweep / 2.0).sin_cos();
    let middle: Vec2 = arc.u * cos + arc.v * sin;
    let (want_sin, want_cos) = direction.to_radians().sin_cos();
    let same = middle.normalize() - Vec2::new(want_cos, want_sin);
    (arc.sweep.abs().to_degrees() - turn).abs() < NEAR && same.hypot() < NEAR
}

/// A whole ellipse, one side.
pub(super) fn of_ellipse(amount: u8) -> usize {
    4 * usize::from(amount) + 7
}

/// A `NURBSTo` or a Bezier row of `degree` over `spans` spans: `SketchAmount` and a step for each degree of each span.
pub(super) fn of_nurbs(amount: u8, degree: usize, spans: usize) -> usize {
    usize::from(amount).saturating_add(degree.saturating_mul(spans.max(1))).max(LEAST)
}

/// A spline of `points` control points, the point before `SplineStart` among them.
pub(super) fn of_spline(amount: u8, points: usize) -> usize {
    usize::from(amount).saturating_add(points.saturating_sub(1)).max(LEAST)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/effects/sketch/steps/tests.rs"]
mod tests;
