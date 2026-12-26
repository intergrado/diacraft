//! One segment of a run of a master's figure: a straight line or a curve.

use kurbo::{Affine, PathEl, Point, flatten};

use super::run::{TOUCH, TURN};
use crate::draw::MAX_COORD;

/// How closely a curve is followed by straight steps, in inches; [`FLAT_SHARE`] of its length for a long one, so that no curve takes many steps.
const FLATNESS: f64 = 1.0e-4;

/// See [`FLATNESS`].
const FLAT_SHARE: f64 = 1.0e-5;

/// A line no longer than this, in inches, has no length: a built value is worked out to nine decimals.
const NO_LENGTH: f64 = 1.0e-9;

/// One segment of a run: its ends, the control points of a curve, and whether its row is one that a rounding rounds (a line or an arc).
#[derive(Clone, Copy)]
pub(super) struct Piece {
    pub(super) from: Point,
    pub(super) control: Option<(Point, Point)>,
    pub(super) to: Point,
    pub(super) rounds: bool,
}

impl Piece {
    /// The piece where `place` puts it.
    pub(super) fn placed(self, place: Affine) -> Piece {
        Piece { from: place * self.from, control: self.control.map(|(a, b)| (place * a, place * b)), to: place * self.to, ..self }
    }

    /// Whether it goes anywhere: a segment of no length is no side of the path, and no corner.
    pub(super) fn moves(&self) -> bool {
        [Some(self.to), self.control.map(|c| c.0), self.control.map(|c| c.1)].into_iter().flatten().any(|at| at.distance(self.from) > TOUCH)
    }

    /// Whether it is a line too short for a side of the path that still paints a dot.
    pub(super) fn is_dot(&self) -> bool {
        !self.moves() && self.from.distance(self.to) > NO_LENGTH
    }

    /// Gives `point` each point of the piece after its start, a curve as straight steps. A curve that no page can hold is its chord.
    pub(super) fn follow(&self, mut point: impl FnMut(Point)) {
        let Some((first, second)) = self.control else { return point(self.to) };
        let length = first.distance(self.from) + second.distance(first) + self.to.distance(second);
        if !length.is_finite() || length > MAX_COORD {
            return point(self.to);
        }
        flatten([PathEl::MoveTo(self.from), PathEl::CurveTo(first, second, self.to)], FLATNESS.max(length * FLAT_SHARE), |element| {
            if let PathEl::LineTo(at) = element {
                point(at);
            }
        });
    }

    /// Whether the path turns where `next` follows this piece.
    pub(super) fn turns_into(self, next: Piece) -> bool {
        let (first, second) = self.control.unwrap_or((self.from, self.to));
        let (next_first, next_second) = next.control.unwrap_or((next.from, next.to));
        // The way this one arrives and the way the next one leaves: from the nearest control point that is not the end itself.
        let arriving = [second, first, self.from].into_iter().map(|at| self.to - at).find(|way| way.hypot() > TOUCH);
        let leaving = [next_first, next_second, next.to].into_iter().map(|at| at - next.from).find(|way| way.hypot() > TOUCH);
        arriving.zip(leaving).is_some_and(|(a, b)| {
            let turn = a.cross(b).atan2(a.dot(b)).abs();
            turn > TURN && std::f64::consts::PI - turn > TURN
        })
    }
}
